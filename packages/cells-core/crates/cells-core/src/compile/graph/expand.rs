//! What the stamping makes after it stamps the templates, before
//! any port has its reads (`Builder::resolve_all`): copies of a list type
//! take their referent's ports, `$ref` children are placed, collects
//! gather their copies and count them, and point lists get their points.
//! And last, the holds: a held element's alias of another element's port
//! becomes a cell of its own, shared by the elements held alike.
//! Each makes the definitions of the nodes it makes.

use super::walk::{At, Present};
use super::*;
use crate::components::types::Wanted;
use crate::components::{ArgFrom, MADE_POINT, PropFrom};
use crate::error::Error;

/// Stamping, after the templates: list copies, `$ref` children, collects and
/// point lists placed, and the holds, as a build does before resolving.
impl<'c> Stamp<'c> {
    /// Give a copy of a list type, element `e` of template `t`, its ports:
    /// as many as its referent has public, each reading the referent's
    /// with the extend's label, its referent placed first when it is such
    /// a copy too. With no referent (an index past the count), the plan's
    /// ports, read as the plan says; and so for the copy that closes a
    /// loop of copies, whose referent is still being placed and has no
    /// ports to read, after failing. False, placing nothing, for a copy
    /// that waits for the collects (`copies_gathered`), or of one, before
    /// they gather: it is placed after them.
    pub(super) fn place_list_copy(
        &mut self,
        t: TemplateId,
        e: ElemId,
        visiting: &mut Vec<(TemplateId, ElemId)>,
    ) -> bool {
        let plan = self.c.plans.templates[t.index()].plan(e);
        if plan.list != ListLen::AsReferent
            || self.g.n_ports[t.index()][e.index()] != 0
            || self.g.list_copies.contains_key(&(t, e))
        {
            return true;
        }
        if !self.collects_done && self.c.plans.copies_gathered(t, e) {
            self.wait_for_collects(t, e);
            return false;
        }
        let outer = std::mem::take(&mut self.items);
        let referent = plan.extend.and_then(|p| self.extend_referent(p, t, e));
        // One of several by the position of an iteration (`$c[$i]`).
        let items = std::mem::replace(&mut self.items, outer).count;
        let Some((referent, label)) = referent else {
            self.element_ports(t, e, plan.props.len());
            return true;
        };
        // The referent's own walk is not this one's.
        let need = self.need;
        if let Comp::Elem(rt, re) = referent {
            visiting.push((t, e));
            // A loop of copies, each placed before the one it copies: the
            // referent is one this walk is still placing, with no ports
            // yet.
            let on_loop = visiting.iter().position(|&k| k == (rt, re));
            let placed = on_loop.is_some() || self.place_list_copy(rt, re, visiting);
            if let Some(from) = on_loop {
                let copies = visiting[from..].to_vec();
                visiting.pop();
                self.fail_loop_of_copies(referent, &copies);
                self.element_ports(t, e, plan.props.len());
                return true;
            }
            visiting.pop();
            if !placed {
                self.need = need;
                self.wait_for_collects(t, e);
                return false;
            }
        }
        self.need = need;
        let n = self.n_public(referent);
        self.element_ports(t, e, n);
        self.g.list_copies.insert((t, e), n);
        self.copy_shape(Comp::Elem(t, e), referent);
        for pi in 0..n {
            let (s, target) = (self.g.port(t, e, pi), self.slot(referent, pi));
            let target = self.as_expr(target, (t, e), pi, &label);
            self.set(s, Def::Alias(target));
            self.label(s, target, &label);
        }
        if items > 1
            && let Some(p) = plan.extend
        {
            let outer = std::mem::take(&mut self.items);
            self.place_later(t, p, Comp::Elem(t, e), items);
            self.items = outer;
        }
        // A flag written on the copy that holds it always is its own, as
        // the build keeps it (#4557).
        let component_type = self.c.plans.templates[t.index()].row(e).component_type;
        for k in 0..crate::components::HOLD_PROPS.len() {
            let Some(pi) = component_type.hold_prop(k).filter(|&pi| pi < n) else {
                continue;
            };
            let plan = self.c.plans.templates[t.index()].plan(e);
            if matches!(plan.props.get(pi), Some(Source::Leaf(Leaf::Const(v))) if *v == 1.0) {
                let s = self.g.port(t, e, pi);
                self.set(s, Def::Const(Known::of(1.0)));
            }
        }
        // And a choice input's `inline` written on it (#3692).
        let plan = self.c.plans.templates[t.index()].plan(e);
        if let Some((pi, v)) =
            crate::components::own_copy_inline(component_type, |pi| plan.props.get(pi).cloned())
            && pi < n
        {
            let s = self.g.port(t, e, pi);
            self.set(s, Def::Const(Known::of(v)));
        }
        true
    }

    /// A loop of copies of a list type (`copies`, each placing the next,
    /// the last placing the first), which `referent` names: an error at
    /// each copy written on it, each boxed, and the rest shown
    /// (DIAGNOSTICS-2.4, 2.5, #5013). Where only one is written, one error
    /// at it.
    fn fail_loop_of_copies(&mut self, referent: Comp, copies: &[(TemplateId, ElemId)]) {
        let label = self.comp_label(referent);
        let tpls = &self.c.plans.templates;
        let mut marks: Vec<NodeId> = copies
            .iter()
            .map(|&(t, e)| tpls[t.index()].row(e).node)
            .filter(|&n| n != NodeId::NONE)
            .collect();
        marks.order();
        marks.dedup();
        if marks.len() < 2 || self.failure.is_some() {
            self.fail(Error::Cycle(label));
            return;
        }
        let boxes = marks[1..].to_vec();
        self.failure = Some(Failure {
            error: Error::CycleAt {
                label,
                marks: marks.clone(),
                boxes,
            },
            node: Some(marks[0]),
        });
    }

    /// Copy `e` of template `t` waits for the collects (`place_list_copy`).
    fn wait_for_collects(&mut self, t: TemplateId, e: ElemId) {
        if !self.waiting.contains(&(t, e)) {
            self.waiting.push((t, e));
        }
    }

    /// Whether `$ref` child `id` of template `t` names a copy that waits for
    /// the collects: it is placed after that copy is.
    pub(super) fn waits_for_collects(&mut self, t: TemplateId, id: RefChildId) -> bool {
        let RefChildPlan::Ref(p) =
            self.c.plans.templates[t.index()].tables.ref_child_plans[id.index()]
        else {
            return false;
        };
        let echo = self.c.plans.names_echo(p);
        if self.waiting.is_empty() && !echo {
            return false;
        }
        let (mut at, _, _) = self.resolve(p, t);
        for _ in 0..64 {
            let At::Comp(Comp::Elem(rt, re)) = at else {
                return false;
            };
            if self.waiting.contains(&(rt, re)) {
                return true;
            }
            // An echo read through an extend of what a collect gathers.
            match self.c.plans.templates[rt.index()].row(re).extend {
                Some(q) if echo && self.c.plans.names_gathered(q) => return true,
                Some(q) if echo => at = self.resolve(q, rt).0,
                _ => return false,
            }
        }
        false
    }

    /// Place `$ref` child `id` of template `t` ([`Self::place_one`]); where
    /// it names one of several things by the position of an iteration
    /// (`$c[$i]`), each of the others too, in later iterations
    /// (`over_items`).
    pub(super) fn place(&mut self, t: TemplateId, id: RefChildId) {
        let outer = std::mem::take(&mut self.items);
        self.place_one(t, id);
        let count = std::mem::take(&mut self.items).count;
        if count > 1
            && let RefChildPlan::Ref(p) =
                self.c.plans.templates[t.index()].tables.ref_child_plans[id.index()]
        {
            self.place_later(t, p, Comp::Made(self.ref_children[&(t, id)]), count);
        }
        self.items = outer;
    }

    /// Give each port of `made`, placed as what plan `p` names in the first
    /// iteration, its definitions in later ones: the same of each of the
    /// `count` things it names one of.
    fn place_later(&mut self, t: TemplateId, p: RefId, made: Comp, count: usize) {
        let item = |this: &mut Self, at: usize| {
            this.items = Items {
                at: Some(at),
                count: 0,
            };
            match this.resolve(p, t) {
                (At::Comp(c), _, label) => Some((c, label)),
                _ => None,
            }
        };
        let Some((first, _)) = item(self, 0) else {
            return;
        };
        let n = self.n_public(made);
        for at in 1..count {
            let Some((other, label)) = item(self, at) else {
                continue;
            };
            for pi in 0..n {
                let s = self.slot(made, pi);
                let def = match made {
                    // A copy of a list type reads the referent's ports.
                    Comp::Elem(t, e) if self.has_port(other, pi) => {
                        let read = self.slot(other, pi);
                        Some(Def::Alias(self.as_expr(read, (t, e), pi, &label)))
                    }
                    _ => self.def_over(s, first, other, 8),
                };
                if let Some(def) = def {
                    for &read in def.reads() {
                        self.label(s, read, &label);
                    }
                    self.g.later.push((s, def));
                }
            }
            // A longer list's entries past the first's, with its last port.
            for pi in self.n_public(first)..self.n_public(other) {
                let (s, read) = (self.slot(made, n - 1), self.slot(other, pi));
                self.label(s, read, &label);
                self.g.later.push((s, Def::Alias(read)));
            }
        }
    }

    /// The definition of node `s` with every read of a port of `from` one of
    /// the same port of `to`, through the values it reads; none where it
    /// reads no port of `from`.
    fn def_over(&mut self, s: GraphNode, from: Comp, to: Comp, depth: u32) -> Option<Def> {
        let mut def = self.g.defs[s.index()].clone();
        let mut reads = def.reads().to_vec();
        let mut changed = false;
        for read in &mut reads {
            let over = match self.comp_of(*read) {
                Some((c, pi)) if c == from => (self.has_port(to, pi)).then(|| self.slot(to, pi)),
                None if depth > 0 => {
                    let t = self.g.nodes[read.index()].template;
                    self.def_over(*read, from, to, depth - 1)
                        .map(|def| self.value(t, def))
                }
                _ => None,
            };
            if let Some(over) = over {
                (*read, changed) = (over, true);
            }
        }
        if !changed {
            return None;
        }
        match &mut def {
            Def::Alias(n) | Def::VecOut(n, _) => *n = reads[0],
            Def::Op(op) => def = Def::op(**op, reads),
            Def::Unset | Def::Given(_) | Def::Const(_) => {}
        }
        Some(def)
    }

    /// Place `$ref` child `id` of template `t`: the missing value is a
    /// number holding it; a prop is a number or a text aliasing it; a
    /// whole component is a copy aliasing its public ports, or for an
    /// input not read through an iteration the value type it reads as,
    /// each port aliasing the input's of that name.
    fn place_one(&mut self, t: TemplateId, id: RefChildId) {
        let RefChildPlan::Ref(p) =
            self.c.plans.templates[t.index()].tables.ref_child_plans[id.index()]
        else {
            return;
        };
        let m = self.ref_children[&(t, id)];
        self.context = self.c.plans.refs[p.index()].node;
        let (at, prop, label) = self.resolve(p, t);
        // A tag made from another type can lack ports its own type has: it
        // is refused here, before they are read.
        if let At::Comp(Comp::Elem(rt, re)) = at {
            let row = self.c.plans.templates[rt.index()].row(re);
            let ports = self.g.n_ports[rt.index()][re.index()] as usize;
            if self.n_public(Comp::Elem(rt, re)) > ports
                && let Some(q) = self.c.plans.templates[rt.index()].plan(re).extend
            {
                let context = std::mem::replace(&mut self.context, row.node);
                let made = self.extend_referent(q, rt, re);
                self.context = context;
                if made.is_none() && self.failure.is_some() {
                    return;
                }
            }
        }
        let through_iteration = match &at {
            At::Iter(_) => true,
            At::Chosen { items, .. } => items.iter().any(|i| matches!(i, At::Iter(_))),
            _ => false,
        };
        // What stands for a choice's pick is hidden with the choice.
        if let At::Comp(Comp::Made(w)) = at
            && matches!(self.g.made[w as usize].kind, MadeKind::StandIn { .. })
        {
            self.picked.extend(self.g.made[w as usize].owner);
        }
        // A text or LaTeX after the prop (#4417) is one text, as an entry
        // is one value.
        let entries = !self.c.plans.refs[p.index()].entries.is_empty()
            || self.c.plans.refs[p.index()].then.is_some();
        // What an index from a value names whole (`$r[$i]`), or a list of it:
        // a stand-in for whichever item it is, as the build has it.
        let (at, label) = match at {
            At::Chosen { .. }
                if !entries
                    && prop.is_none_or(|rp| {
                        rp.is_own_parts() || crate::components::types::reads_whole_list(rp.sel)
                    }) =>
            {
                match self.chosen_component(at, &label, t, Some(Comp::Made(m)), None) {
                    at @ At::Chosen { .. } => (at, label),
                    at => (at, Label::new()),
                }
            }
            at => (at, label),
        };
        // An entry two cells wide is a point (an entry of a sort of
        // points, #4313).
        let point_entry = self.c.plans.refs[p.index()]
            .entries
            .last()
            .is_some_and(|x| x.width == 2)
            && self.c.plans.refs[p.index()].then.is_none();
        // A prop that is the referent's own value, several cells (a
        // point's `coords`), shows as the referent (ADR 0024), but in a
        // graph, as the build places it.
        let in_graph = self.c.plans.value_places.contains_key(&p)
            && self.c.plans.refs[p.index()].names_coords(self.c.dast);
        let prop = prop.filter(|rp| entries || in_graph || !rp.is_own_parts());
        // A choice input that selects several is the list of the values
        // chosen (#3691), as the build places it.
        let bare_list = match &at {
            At::Comp(c @ Comp::Elem(rt, re)) if prop.is_none() && !entries => {
                let ty = self.component_type(*c);
                let plan = self.c.plans.templates[rt.index()].plan(*re);
                crate::components::bare_sequence(ty, |pi| plan.props.get(pi).cloned())
                    .map(|sel| RefProp::of(ty, sel))
            }
            _ => None,
        };
        let prop = prop.or(bare_list);
        // An entry shows hidden by its own hide.
        if let (true, At::Comp(list), Some(rp)) = (entries, &at, &prop)
            && rp.sel == PropSel::At(PropAt::List)
        {
            self.view_reads_hides(*list);
        }
        match (at, prop) {
            (At::Missing, _) => {
                let ty = Role::Value.ty();
                self.place_value(m, ty);
                let s = self.slot(Comp::Made(m), ty.scalar_prop().expect("a value"));
                let missing = self.missing();
                self.set(s, Def::Alias(missing));
            }
            // A list prop of one cell an entry (`$s.values`) shows as a
            // list of its entries, as the build places it.
            // So does a point's `xs`, its coordinates as a list (#2989).
            (at, Some(prop))
                if !entries
                    && (prop.sel.is_list_parts()
                        || matches!(at, At::Comp(c)
                            if self.value_list_width(c, prop.sel) == Some(1))) =>
            {
                let comp = match &at {
                    At::Comp(c) => Some(*c),
                    _ => None,
                };
                // A point's coordinates whose count follows a value (#2989):
                // each it can have, live as many as it has.
                let coords = self.live_coords(p, &at, prop, label.clone(), t);
                let live = comp.and_then(|c| self.shape(c).live_of(prop.sel));
                let (mut targets, counted, label) = match coords {
                    Some((parts, live, label)) => (parts, live, label),
                    None => {
                        let (targets, label) = self.port_targets(p, at, Some(prop), label, t, None);
                        (targets, None, label)
                    }
                };
                // A counted list of none is one missing entry, as the build
                // places it.
                if targets.is_empty()
                    && matches!(live, Some(crate::components::Live::Counted { .. }))
                {
                    let missing = self.missing();
                    targets.push(Some(missing));
                }
                let live = match live {
                    Some(crate::components::Live::Prop(i)) => comp.map(|c| self.slot(c, i)),
                    // How many of its entries hold a value, as the build
                    // counts them.
                    Some(crate::components::Live::Counted { unsubmitted }) => {
                        let mut count = None;
                        for &target in &targets {
                            let target = self.or_missing(target);
                            let held = self.op(t, OpSpec::IsFinite, vec![target]);
                            count = Some(match count {
                                None => held,
                                Some(n) => self.op(t, OpSpec::Add, vec![n, held]),
                            });
                        }
                        // A blank until the first submission, as the build
                        // counts it.
                        match (count, unsubmitted) {
                            (Some(n), Some(pi)) if let Some(c) = comp => {
                                let one = self.constant(1.0);
                                let subs = self.slot(c, pi);
                                // None yet, the count missing before any.
                                let some = self.op(t, OpSpec::Le, vec![one, subs]);
                                let none = self.op(t, OpSpec::Not, vec![some]);
                                Some(self.op(t, OpSpec::Add, vec![n, none]))
                            }
                            (count, _) => count,
                        }
                    }
                    None => counted,
                };
                // Read bare, none chosen shows as one blank.
                let live = match live {
                    Some(n) if bare_list.is_some() => {
                        let one = self.constant(1.0);
                        Some(self.op(t, OpSpec::Max, vec![n, one]))
                    }
                    live => live,
                };
                let held = targets
                    .first()
                    .copied()
                    .flatten()
                    .map(|n| self.value_type(n));
                let ty = match (prop.of.shows_as(prop.sel), held) {
                    _ if self.c.plans.boolean_refs.contains(&p) => Role::BooleanValues.ty(),
                    (Some(Role::BooleanValue), _) => Role::BooleanValues.ty(),
                    (_, Some(PortType::Text)) => Role::TextValues.ty(),
                    (_, Some(PortType::Math)) => Role::MathValues.ty(),
                    _ => Role::NumberValues.ty(),
                };
                let ty = if live.is_some() {
                    crate::build::capped_list_type(ty)
                } else {
                    ty
                };
                let shape = crate::components::ListShape::new(ty, None);
                let n = ty.prop_defs().len() + shape.list_props(targets.len());
                self.place_as(m, ty, n);
                let missing = self.missing();
                for pi in 0..n {
                    let s = self.slot(Comp::Made(m), pi);
                    self.set(s, Def::Alias(missing));
                }
                for (k, &target) in targets.iter().enumerate() {
                    if let Some(pi) = shape.list_slot(n, k + 1, 0) {
                        let s = self.slot(Comp::Made(m), pi);
                        let target = self.or_missing(target);
                        self.set(s, Def::Alias(target));
                        self.label(s, target, &label);
                    }
                }
                match live {
                    // Capped: as long as the referent's live length, each
                    // entry's row hidden past it, as the build places it.
                    Some(live) => {
                        if let Some(pi) = ty.live_len() {
                            let s = self.slot(Comp::Made(m), pi);
                            self.set(s, Def::Alias(live));
                        }
                        for (k, pi) in shape.hide_slots(n).enumerate() {
                            let at = self.constant((k + 1) as f64);
                            let past = self.op(t, OpSpec::Lt, vec![live, at]);
                            let s = self.slot(Comp::Made(m), pi);
                            self.set(s, Def::Alias(past));
                        }
                    }
                    None => {
                        for pi in shape.hide_slots(n) {
                            let s = self.slot(Comp::Made(m), pi);
                            self.set(s, Def::Const(Known::of(0.0)));
                        }
                    }
                }
                let rows = self.rows_of(Comp::Made(m), t, &[], &[]);
                if !rows.is_empty() {
                    self.g.made[m as usize].children = rows;
                }
            }
            // A list of points whole (`$pg.vertices`) shows as a list of
            // its points, as the build places it (#3447).
            (at @ At::Comp(c), Some(prop))
                if !entries
                    && prop.sel == PropSel::At(PropAt::List)
                    && self.shape(c).lists_points() =>
            {
                let live = self.component_type(c).live_len().map(|pi| self.slot(c, pi));
                let (targets, label) = self.port_targets(p, at, Some(prop), label, t, None);
                self.place_point_list(m, t, &targets, live, &label);
            }
            // A table's points whole (a segment's `endpoints`) shows as a
            // list of them (#3447).
            (At::Comp(c), Some(prop)) if !entries && prop.sel == PropSel::TableList => {
                let ty = self.component_type(c);
                let targets: Vec<Option<GraphNode>> = ty
                    .table_point_positions()
                    .iter()
                    .flatten()
                    .map(|&pi| Some(self.slot(c, pi as usize)))
                    .collect();
                self.place_point_list(m, t, &targets, None, &label);
            }
            // One point of a list of points (`$pg.vertices[2]`) shows as
            // that point (#3447).
            (at, Some(prop))
                if !entries
                    && matches!(prop.sel, PropSel::At(PropAt::Item(_)))
                    && (prop.of.lists_points()
                        || matches!(at, At::Comp(c) if self.shape(c).lists_points())) =>
            {
                let (targets, label) = self.port_targets(p, at, Some(prop), label, t, Some(2));
                self.place_value(m, Role::ListPoint.ty());
                self.made_point(m, &targets, &label);
                self.count_coords(m, prop.of, t);
            }
            // An entry of a sort of points shows as that point (#4313).
            (at, Some(prop)) if point_entry => {
                let (targets, label) = self.port_targets(p, at, Some(prop), label, t, Some(2));
                self.place_value(m, Role::ListPoint.ty());
                self.made_point(m, &targets, &label);
                self.count_coords(m, prop.of, t);
            }
            // A point's coordinates in a graph are a math at the anchor the
            // graph keeps, as the build makes them (graph.children, #5979).
            (at, Some(prop)) if in_graph && prop.is_coords() => {
                let owner = self.component_named(&at);
                let (kind, inputs, label) = self
                    .made_coords(p, &at, prop, label.clone(), t)
                    .unwrap_or_else(|| {
                        let (parts, label) = self.port_targets(p, at, Some(prop), label, t, None);
                        let count = self.constant(parts.len() as f64);
                        let kind = SymKind::live_coords(parts.len(), false);
                        (
                            kind,
                            std::iter::once(Some(count)).chain(parts).collect(),
                            label,
                        )
                    });
                let ty = Role::MathValue.ty();
                self.place_value(m, ty);
                let s = self.slot(Comp::Made(m), ty.scalar_prop().expect("a value"));
                let inputs: Vec<GraphNode> =
                    inputs.into_iter().map(|n| self.or_missing(n)).collect();
                for &n in &inputs {
                    self.label(s, n, &label);
                }
                self.set(s, Def::op(GraphOp::Spec(OpSpec::Sym(kind)), inputs));
                if let Some(owner) = owner {
                    self.owner_settings(Comp::Made(m), ty, owner);
                }
                self.place_in_graph(m, t, p);
            }
            // Two cells that are a point (a circle's `center`) show as one.
            (at, Some(prop)) if !entries && prop.is_pair() => {
                // A point's or a vector's coordinates are as many as it has
                // (#2989); shown as a point of their first two.
                let expected = (!prop.is_coords()).then_some(2);
                // Or as many as a value gives, as the build places it.
                let coords = self.live_coords(p, &at, prop, label.clone(), t);
                let counted = coords.is_some();
                let (targets, live, label) = coords.unwrap_or_else(|| {
                    let (targets, label) = self.port_targets(p, at, Some(prop), label, t, expected);
                    (targets, None, label)
                });
                let ty = Role::ListPoint.ty();
                self.place_value(m, ty);
                self.made_point(m, &targets, &label);
                if !counted && targets.len() == 2 {
                    self.count_coords(m, prop.of, t);
                }
                if let Some(n) = ty.prop_index("numDimensions").filter(|_| counted) {
                    let s = self.slot(Comp::Made(m), n);
                    let live = self.or_missing(live);
                    self.set(s, Def::Alias(live));
                    self.label(s, live, &label);
                }
            }
            (at, Some(prop)) => {
                // A prop its element types (an answer's `submitted`), of an
                // element planning decided reads as a boolean (#3706).
                // An answer's credit shows the digits the answer asks
                // (#3760).
                let credit_digits = match &at {
                    At::Comp(c) => self
                        .component_type(*c)
                        .credit_digits(prop.sel)
                        .map(|digits| self.slot(*c, digits)),
                    _ => None,
                };
                // The component whose property it is, whose display
                // settings it shows with (PROPERTIES-1.1); an entry has
                // its own first (LISTS-1.5).
                let owner = match &at {
                    // Not a count, as planning's `owner_setting` has it.
                    At::Comp(c) if !entries && !prop.of.prop_is_integer(&prop.name()) => Some(*c),
                    _ => None,
                };
                // Or an entry of a list that decides its entries are
                // booleans (a sort's), as the build has it.
                let boolean = match &at {
                    At::Comp(Comp::Elem(rt_t, re)) => {
                        prop.of.prop_by_element(prop.sel)
                            && self.c.plans.templates[rt_t.index()].plan(*re).reads_as
                                == Some(Role::BooleanValue.ty())
                    }
                    _ => false,
                } || matches!(&at, At::Comp(c)
                    if prop.sel == PropSel::At(PropAt::List)
                        && !self.c.plans.refs[p.index()].entries.is_empty()
                        && self.shape(*c).own == Some(crate::components::EntryKind::Boolean))
                    || self.c.plans.boolean_refs.contains(&p);
                let (targets, label) = self.port_targets(p, at, Some(prop), label, t, Some(1));
                // A prop that stands for an expression shows the expression
                // where it holds one, a lowered math its text as written, as
                // the build places it.
                let (target, label) = match targets.first().copied().flatten() {
                    Some(n) => match self.expr_target(n) {
                        Some(expr) => (Some(expr), label),
                        None => match self.lowered_form(n, t, &label) {
                            Some(form) => (Some(form), Label::new()),
                            None => (Some(n), label),
                        },
                    },
                    None => (None, label),
                };
                // A derived prop's operator says what it holds, made just
                // now (ADR 0127).
                let held = match prop.sel.derived() {
                    Some((op, _)) => Some(match crate::components::derived::holds(op) {
                        2 => PortType::Text,
                        1 => PortType::Math,
                        _ => PortType::Num,
                    }),
                    None => target.map(|n| self.value_type(n)),
                };
                // A number its type declares a math shows as a math of
                // it, as the build makes it (CORE-REQUESTS row 117).
                let as_math = held == Some(PortType::Num) && prop.of.declares_math(prop.sel);
                // A text or LaTeX after the prop is a text, whatever the
                // prop shows as (a boolean entry's `text`, #4378).
                let then = self.c.plans.refs[p.index()].then;
                let component_type = match prop.of.shows_as(prop.sel) {
                    _ if let Some(then) = then => then.role().ty(),
                    Some(role) => role.ty(),
                    None if boolean => Role::BooleanValue.ty(),
                    None if held == Some(PortType::Text) => Role::TextValue.ty(),
                    None if held == Some(PortType::Math) || as_math => Role::MathValue.ty(),
                    None => Role::Value.ty(),
                };
                self.place_value(m, component_type);
                let s = self.slot(
                    Comp::Made(m),
                    component_type.scalar_prop().expect("a value"),
                );
                let target = self.or_missing(target);
                if as_math && component_type == Role::MathValue.ty() {
                    // A number that is no number, a segment's length over a
                    // coordinate `a`, is its math (ADR 0139).
                    self.set(
                        s,
                        Def::op(
                            GraphOp::Spec(OpSpec::Sym(SymKind::NumberAsMath {
                                writes: false,
                                symbolic: true,
                            })),
                            vec![target],
                        ),
                    );
                } else {
                    self.set(s, Def::Alias(target));
                }
                self.label(s, target, &label);
                if let Some(digits) = credit_digits
                    && let Some(pi) = component_type.prop_index("displayDigits")
                {
                    let d = self.slot(Comp::Made(m), pi);
                    self.set(d, Def::Alias(digits));
                } else if let Some(owner) = owner {
                    // Its owner's display settings, as the view reads them
                    // through it, so a copy of it holds them (#4418).
                    self.owner_settings(Comp::Made(m), component_type, owner);
                }
                self.place_in_graph(m, t, p);
            }
            (at, None) => {
                let Some(mut referent) = self.single_component(at) else {
                    return;
                };
                // A group of one left uncopied (the one a point is in, in the
                // point's label) is the one it holds (NAMES-1.3, #5517).
                while self.component_type(referent).plays(Role::Group)
                    && let [one] = self.shown_children(referent)[..]
                {
                    referent = one;
                }
                let rt = self.component_type(referent);
                // What a bare reference to it reads as: its type's, else
                // what planning decided of it (an answer's submitted
                // response, #4016).
                let (reads_as, several) = match referent {
                    Comp::Elem(rt_t, re) => {
                        let plan = self.c.plans.templates[rt_t.index()].plan(re);
                        (rt.reads_as().or(plan.reads_as), plan.several_responses)
                    }
                    Comp::Made(_) => (rt.reads_as(), false),
                };
                if several && !through_iteration {
                    let name = match referent {
                        Comp::Elem(rt_t, re) => {
                            let row = self.c.plans.templates[rt_t.index()].row(re);
                            self.c.dast.strings.get(row.name).trim().to_string()
                        }
                        Comp::Made(_) => String::new(),
                    };
                    self.fail(Error::SeveralResponses(name));
                    return;
                }
                // Its value is no copy of it (REFERENCES-1.3).
                // A case is no component (REFERENCES-1.9): its name alone names
                // nothing, whatever it tells about its condition.
                if rt.plays(Role::CaseCondition) {
                    self.fail(Error::UnknownName(self.display()));
                    return;
                }
                if rt.def().flags.not_extendable && (through_iteration || reads_as.is_none()) {
                    self.fail(Error::BannedFor {
                        reason: "names",
                        message: format!(
                            "copying a whole <{}>: reference its interface names instead",
                            rt.tag()
                        ),
                    });
                    return;
                }
                // A list over a value in an iteration or a pick is its value
                // too, as the build has it (#4531).
                // Only what a reader works is itself through an iteration:
                // a label there reads as its text still (#5817).
                let through_iteration = through_iteration
                    && rt.def().item.is_none()
                    && (reads_as.is_none() || rt.reader_works());
                // A type a bare reference reads as a value is no copy of it.
                if !rt.copyable() && !rt.gathers() && (through_iteration || reads_as.is_none()) {
                    self.fail(Error::UncopyableType(rt.tag().into()));
                    return;
                }
                match (through_iteration, reads_as) {
                    (false, Some(as_type)) => {
                        let defs = as_type.prop_defs();
                        self.place_as(m, as_type, defs.len());
                        for (pi, def) in defs.iter().enumerate() {
                            let s = self.slot(Comp::Made(m), pi);
                            match rt
                                .value_alias(as_type, def.name)
                                .and_then(|n| rt.prop_index(n))
                            {
                                Some(rp) if rp < self.n_public(referent) => {
                                    let target = self.slot(referent, rp);
                                    self.set(s, Def::Alias(target));
                                    self.label(s, target, &label);
                                }
                                _ => {
                                    let value = match (self.c.plans.value_defaults)
                                        .get(&(as_type, def.name))
                                        .filter(|_| rt.is_input())
                                    {
                                        Some(&v) => self.constant(v),
                                        None => self.missing(),
                                    };
                                    self.set(s, Def::Alias(value));
                                }
                            }
                        }
                    }
                    _ => {
                        let n = self.n_public(referent);
                        self.place_as(m, rt, n);
                        self.copy_shape(Comp::Made(m), referent);
                        for pi in 0..n {
                            let (s, target) =
                                (self.slot(Comp::Made(m), pi), self.slot(referent, pi));
                            self.set(s, Def::Alias(target));
                            self.label(s, target, &label);
                        }
                        // A copy of an iteration's item, which no source
                        // writes, is the value it holds.
                        if let Comp::Elem(rt_t, re) = referent
                            && self.c.plans.templates[rt_t.index()].row(re).node == NodeId::NONE
                        {
                            self.place_in_graph(m, t, p);
                        }
                        self.held_where_placed(m, t, referent);
                        // A copy of a list has rows of its own over its
                        // entries.
                        let rows = self.rows_of(Comp::Made(m), t, &[], &[]);
                        if !rows.is_empty() {
                            self.rows_placed_as(Comp::Made(m), &rows, referent);
                            self.g.made[m as usize].children = rows;
                        } else if rt.holds_list_points() {
                            self.point_copies.push((m, referent, t));
                        }
                        // A copy of a collect holds copies of what it
                        // gathers, as the build makes them (CORE-REQUESTS
                        // row 97): what reads it reads them.
                        if rt.gathers() {
                            self.g.made[m as usize].gathers_of = Some(referent);
                        }
                    }
                }
            }
        }
    }

    /// Copy `m` of `referent`, held too while the nearest container that has
    /// `fixed` or `fixLocation` holds it by a value (#5802), as the build's
    /// `held_where_placed` has it; one held always needs no value.
    fn held_where_placed(&mut self, m: u32, t: TemplateId, referent: Comp) {
        let ty = self.component_type(Comp::Made(m));
        let placed = match self.g.made[m as usize].placed_in {
            Some(e) => Some((t, e)),
            None => self.c.plans.templates[t.index()].parent,
        };
        for k in 0..crate::components::DISABLED {
            let n = self.n_public(Comp::Made(m));
            let pi = ty.hold_prop(k).filter(|&pi| pi < n);
            if pi.is_none() && !ty.gathers() {
                continue;
            }
            let mut at = placed;
            while let Some((gt, ge)) = at {
                let up = self.component_type(Comp::Elem(gt, ge));
                let Some(ci) = up.hold_prop(k) else {
                    at = self.enclosing(gt, ge);
                    continue;
                };
                let planned = &self.c.plans.templates[gt.index()].plan(ge).props[ci];
                if matches!(planned, Source::Leaf(Leaf::Const(_))) {
                    break;
                }
                let around = self.slot(Comp::Elem(gt, ge), ci);
                // Each of what a collect gathers is a copy the build makes,
                // held by it too.
                if ty.gathers() {
                    self.g.view_reads.push(around);
                }
                if let Some(pi) = pi {
                    let own = self.slot(referent, pi);
                    let own = self.op(t, OpSpec::Truthy, vec![own]);
                    let around = self.op(t, OpSpec::Truthy, vec![around]);
                    let s = self.slot(Comp::Made(m), pi);
                    self.set(s, Def::op(GraphOp::Spec(OpSpec::Max), vec![own, around]));
                }
                break;
            }
        }
    }

    /// Where value `m`, which reference `p` makes in template `t`, is drawn
    /// when it is in a graph: the graph keeps it (graph.anchor).
    fn place_in_graph(&mut self, m: u32, t: TemplateId, p: RefId) {
        let ty = self.component_type(Comp::Made(m));
        if let (Some(x), Some(y)) = (ty.prop_index("anchorX"), ty.prop_index("anchorY"))
            && let Some(&k) = self.c.plans.value_places.get(&p)
            && let Some((t, e)) = match self.g.made[m as usize].owner {
                Some(Comp::Elem(t, e)) => Some((t, e)),
                Some(Comp::Made(_)) => None,
                // A case's own child, whose conditional holds it.
                None => self.c.plans.templates[t.index()].parent,
            }
            && let Some((gt, ge, list, repeated)) = self.value_anchors_over(t, e)
        {
            let list = self.slot(Comp::Elem(gt, ge), list);
            let k = match repeated {
                // Another in each iteration.
                Some(body) => {
                    let n = self.value(body, Def::Const(Known::of(f64::from(k))));
                    self.g.scope_leaves.insert(n, ScopeLeaf::Varies);
                    n
                }
                None => self.constant(f64::from(k)),
            };
            let sx = self.slot(Comp::Made(m), x);
            let op = GraphOp::Spec(OpSpec::Sym(SymKind::RowAnchor));
            self.set(sx, Def::op(op, vec![list, k]));
            let sy = self.slot(Comp::Made(m), y);
            self.set(sy, Def::VecOut(sx, 1));
        }
    }

    /// Define every port of made point `m` (a point list's, a reference
    /// child's of two cells), as the build's `made_point` does: its
    /// coordinates, its default prop, alias `coords` with the walk's
    /// `label`; the props no element gives are [`MADE_POINT`]'s constants;
    /// its presentation settings written as a text none (ADR 0089); and
    /// every other prop of its table the missing value, so a prop a point
    /// gains is defined here too.
    fn made_point(&mut self, m: u32, coords: &[Option<GraphNode>], label: &[Coord]) {
        let ty = Role::ListPoint.ty();
        let missing = self.missing();
        for pi in 0..ty.prop_defs().len() {
            let s = self.slot(Comp::Made(m), pi);
            self.set(s, Def::Alias(missing));
        }
        let parts = ty.default_sel().expect("a point's coordinates");
        for (&pi, &coord) in parts.parts().iter().zip(coords) {
            let s = self.slot(Comp::Made(m), usize::from(pi));
            let coord = self.or_missing(coord);
            self.set(s, Def::Alias(coord));
            self.label(s, coord, label);
        }
        for (name, v) in MADE_POINT {
            if let Some(i) = ty.prop_index(name) {
                let s = self.slot(Comp::Made(m), i);
                // As many coordinates as it is given (#2989).
                let v = match name {
                    "numDimensions" => coords.len() as f64,
                    _ => v,
                };
                self.set(s, Def::Const(Known::of(v)));
            }
        }
        for i in ty.setting_props() {
            let s = self.slot(Comp::Made(m), i);
            self.set(s, Def::Const(Known::of(crate::program::MISSING)));
        }
    }

    /// Gives made point `m`, whose two coordinates a component of type `of`
    /// gives, no coordinates while both are missing, as the build's
    /// `count_coords` does.
    fn count_coords(&mut self, m: u32, of: ComponentType, t: TemplateId) {
        let ty = Role::ListPoint.ty();
        if of.gives_its_own_points() {
            return;
        }
        if let ([x, y], Some(n)) = (&ty.entry_ports()[..], ty.prop_index("numDimensions")) {
            let at = |b: &Self, pi| b.slot(Comp::Made(m), pi);
            let (x, y, n) = (at(self, *x), at(self, *y), at(self, n));
            let count = self.coord_count(x, y, t);
            self.set(n, count);
        }
    }

    /// How many coordinates a point of `x` and `y` that may be none has:
    /// two, and none while both are missing.
    pub(super) fn coord_count(&mut self, x: GraphNode, y: GraphNode, t: TemplateId) -> Def {
        let either = self.op(t, OpSpec::BlankTo, vec![x, y]);
        let two = self.constant(2.0);
        Def::op(GraphOp::Spec(OpSpec::BlankWith), vec![either, two])
    }

    /// Made component `m`, placed: of `component_type`, with `n` new
    /// ports.
    /// Place a `$ref` child shown as a value of `component_type`: every
    /// prop of its table, each the missing value until its value prop is
    /// set (an anchor, which nothing gives it).
    fn place_value(&mut self, m: u32, component_type: ComponentType) {
        let n = component_type.prop_defs().len();
        self.place_as(m, component_type, n);
        let missing = self.missing();
        for pi in 0..n {
            let s = self.slot(Comp::Made(m), pi);
            self.set(s, Def::Alias(missing));
        }
    }

    fn place_as(&mut self, m: u32, component_type: ComponentType, n: usize) {
        let t = self.g.made[m as usize].template;
        let base = GraphNode::from_index(self.g.nodes.len());
        for port in 0..n {
            self.node(
                t,
                NodeKind::Made {
                    made: m,
                    port: port as u32,
                },
            );
        }
        let made = &mut self.g.made[m as usize];
        made.component_type = component_type;
        made.base = base;
        made.n_public = n;
    }

    /// A copy of component `c` in template `t`: of its type, each public
    /// port aliasing `c`'s, unlabelled.
    /// The display settings of `made`, a value of type `ty` placed for a
    /// property of `owner`, aliased to the owner's, where it has them
    /// (PROPERTIES-1.1, #4418).
    fn owner_settings(&mut self, made: Comp, ty: ComponentType, owner: Comp) {
        let owner_ty = self.component_type(owner);
        for name in crate::document::DISPLAY_SETTINGS {
            let (Some(pi), Some(oi)) = (ty.prop_index(name), owner_ty.prop_index(name)) else {
                continue;
            };
            if pi >= self.n_public(made) || !self.has_port(owner, oi) {
                continue;
            }
            let (s, from) = (self.slot(made, pi), self.slot(owner, oi));
            self.set(s, Def::Alias(from));
        }
    }

    pub(super) fn copy_of(&mut self, c: Comp, t: TemplateId) -> Comp {
        let n = self.n_public(c);
        let m = self.make(self.component_type(c), t, n, MadeKind::Alias);
        self.copy_shape(Comp::Made(m), c);
        if matches!(c, Comp::Made(of) if self.math_refs.contains(&of)) {
            self.math_refs.insert(m);
        }

        for pi in 0..n {
            let (s, target) = (self.slot(Comp::Made(m), pi), self.slot(c, pi));
            self.set(s, Def::Alias(target));
        }
        Comp::Made(m)
    }

    /// The style number of `copy`, what collect `e` of template `t` gathers
    /// of `of`, where `of` is given none, as the build gives it
    /// (`Builder::collect_style`).
    fn collect_style(&mut self, copy: Comp, of: Comp, (t, e): (TemplateId, ElemId)) {
        let ty = self.component_type(copy);
        let Some(pi) = ty.style_prop() else {
            return;
        };
        let def = match self.style_giver(of) {
            Some(giver) if giver == of => return,
            Some(list) => match self.component_type(list).style_prop() {
                Some(at) => Def::Alias(self.slot(list, at)),
                None => return,
            },
            None => match self.c.plans.collect_style_port(ty, (t, e)) {
                Some(at) => Def::Alias(self.g.port(t, e, at)),
                None => Def::Const(Known::of(1.0)),
            },
        };
        let s = self.slot(copy, pi);
        self.set(s, def);
    }

    /// The node of how many entries list `list` has, where a value gives
    /// it: none for a list of a literal length.
    fn live_length(&self, list: Comp) -> Option<GraphNode> {
        let live = self.component_type(list).live_len()?;
        let mut at = self.slot(list, live);
        while let Def::Alias(n) = self.g.defs[at.index()] {
            at = n;
        }
        let Some((Comp::Elem(t, e), pi)) = self.comp_of(at) else {
            return None;
        };
        let literal = matches!(
            self.c.plans.templates[t.index()].plan(e).props.get(pi),
            Some(Source::Leaf(Leaf::Const(_)))
        );
        (!literal).then_some(at)
    }

    /// The node of the value `k` holds, as the build's
    /// (`Builder::value_slot`).
    fn value_node(&mut self, k: Comp) -> GraphNode {
        let ty = self.component_type(k);
        let Some((expr, value)) = ty.math_ports() else {
            return self.slot(k, ty.scalar_prop().expect("a value"));
        };
        let expr = self.slot(k, expr);
        match self.value_type(expr) {
            PortType::Math => expr,
            _ => self.slot(k, value),
        }
    }

    /// What a collect of values gathers for `row`, a value held otherwise, a
    /// `ty` of its value, as the build makes it (`Builder::value_of_row`).
    fn value_of_row(&mut self, row: Comp, t: TemplateId, ty: ComponentType) -> Comp {
        let math = ty.math_ports();
        let (expr, value) =
            math.unwrap_or_else(|| (usize::MAX, ty.scalar_prop().expect("a value")));
        let held = match self.component_type(row).coords_positions() {
            // A point's coordinates (`$P.coords`): the tuple of them.
            Some((count, parts)) => {
                let kind = SymKind::live_coords(parts.len(), false);
                let inputs = std::iter::once(count).chain(parts);
                let inputs = inputs.map(|pi| self.slot(row, pi)).collect();
                self.op(t, OpSpec::Sym(kind), inputs)
            }
            None => self.value_node(row),
        };
        let m = Comp::Made(self.make(ty, t, ty.prop_defs().len(), MadeKind::Alias));
        let own_expr = math.map(|(expr, _)| self.slot(m, expr));
        let missing = self.missing();
        let hide = self.row_of.get(&row).copied().and_then(|(list, k)| {
            let at = self.shape(list).row_own_hide_slot(self.n_public(list), k)?;
            Some(self.slot(list, at))
        });
        let of = |kind, n| Def::op(GraphOp::Spec(OpSpec::Sym(kind)), vec![n]);
        let anchor = ty.anchor_props().unwrap_or([usize::MAX; 2]);
        // A math value's anchor is none it was given (#4176), the origin, but
        // where the graph it is written in keeps one (#2934), as the build's.
        let row_type = self.component_type(row);
        let row_anchor = (row_type.anchor_props())
            .map(|at| at.map(|pi| self.slot(row, pi)))
            .filter(|at| {
                row_type != crate::components::Role::MathValue.ty()
                    || at
                        .iter()
                        .all(|n| matches!(self.g.defs[n.index()], Def::Op(_) | Def::VecOut(..)))
            });
        for pi in 0..ty.prop_defs().len() {
            let def = if pi == expr {
                match self.value_type(held) {
                    PortType::Math => Def::Alias(held),
                    _ => of(
                        SymKind::NumberAsMath {
                            writes: true,
                            symbolic: true,
                        },
                        held,
                    ),
                }
            } else if pi == value {
                match own_expr {
                    Some(own) => of(SymKind::Evaluate, own),
                    None => Def::Alias(held),
                }
            } else if let PropFrom::Computed { op, args } = ty.prop_defs()[pi].from {
                let inputs = args
                    .iter()
                    .map(|a| match *a {
                        ArgFrom::Prop(p) => self.slot(m, usize::from(p)),
                        ArgFrom::Const(k) => self.constant(k.value()),
                    })
                    .collect();
                Def::op(GraphOp::Spec(op), inputs)
            } else if let Some(h) = hide.filter(|_| Some(pi) == ty.prop_index("hide")) {
                Def::Alias(h)
            } else if Some(pi) == ty.prop_index("written") {
                Def::Const(Known::of(f64::NAN))
            } else if let Some(k) = anchor.iter().position(|&a| a == pi) {
                // Where it is drawn in a graph: where its value is, else
                // the origin, as a math written there with none is.
                match row_anchor {
                    Some(at) => Def::Alias(at[k]),
                    None => Def::Const(Known::of(0.0)),
                }
            } else if let Some(at) = (row_type.prop_index(ty.prop_defs()[pi].name))
                .filter(|&at| row_type != Role::MathValue.ty() && self.has_port(row, at))
            {
                Def::Alias(self.slot(row, at))
            } else {
                Def::Alias(missing)
            };
            let s = self.slot(m, pi);
            self.set(s, def);
        }
        m
    }

    /// [`Self::expand_collect`], unless it has begun: in its turn, or
    /// before it, where another gathers through one of its items.
    pub(super) fn expand_collect_once(&mut self, t: TemplateId, e: ElemId) {
        if !self.collects_begun.insert((t, e)) {
            return;
        }
        let (context, walking) = (self.context, self.walking);
        self.context = self.c.plans.templates[t.index()].row(e).node;
        self.expand_collect(t, e);
        (self.context, self.walking) = (context, walking);
    }

    /// [`Self::expand_point_list`], unless it is expanded: in its turn, or
    /// before it, where a collect gathers one of its points.
    pub(super) fn expand_point_list_once(&mut self, t: TemplateId, e: ElemId) {
        if !self.points_expanded.insert((t, e)) {
            return;
        }
        let (context, walking) = (self.context, self.walking);
        self.context = self.c.plans.templates[t.index()].row(e).node;
        self.expand_point_list(t, e);
        (self.context, self.walking) = (context, walking);
    }

    /// Place made component `m`, which a collect reached, where it is an
    /// indexed `$ref` child still to be placed, after what it names holds;
    /// its reference and the template it is in, for one that is indexed.
    fn place_indexed(&mut self, m: u32) -> Option<(RefId, TemplateId)> {
        if let Some((t, id)) = self.indexed.remove(&m) {
            let RefChildPlan::Ref(p) =
                self.c.plans.templates[t.index()].tables.ref_child_plans[id.index()]
            else {
                return None;
            };
            if self.waits_for_collects(t, id) {
                self.indexed.insert(m, (t, id));
                return None;
            }
            let (context, walking) = (self.context, self.walking);
            let (at, _, _) = self.resolve(p, t);
            self.place_held(&at);
            self.place(t, id);
            (self.context, self.walking) = (context, walking);
            self.indexed_placed.insert(m, (p, t));
        }
        self.indexed_placed.get(&m).copied()
    }

    /// Whether made component `m` is an indexed `$ref` child.
    fn is_indexed(&self, m: u32) -> bool {
        self.indexed.contains_key(&m) || self.indexed_placed.contains_key(&m)
    }

    /// Place the indexed `$ref` children under what a walk arrived at.
    fn place_held(&mut self, at: &At) {
        let mut todo = match at {
            At::Missing => return,
            At::Comp(c) => vec![*c],
            At::Iter(s) => self.root_children(*s),
            At::Chosen { items, .. } => {
                for item in items {
                    self.place_held(item);
                }
                return;
            }
        };
        while let Some(c) = todo.pop() {
            if let Comp::Made(m) = c {
                self.place_indexed(m);
            }
            todo.extend(self.children(c));
        }
    }

    /// Expand collect `e` of template `t`: its children are
    /// copies of the components of its type under what it gathers from,
    /// and its count reads the counts of the repeats whose iterations
    /// hold one, when any does; then it follows their counts.
    pub(super) fn expand_collect(&mut self, t: TemplateId, e: ElemId) {
        let c = self.c;
        let tpl = c.plans.templates[t.index()].view();
        let Body::Collect {
            component_type,
            numbers,
        } = tpl.row(e).body
        else {
            unreachable!("a collect")
        };
        let wanted = Wanted {
            ty: component_type,
            numbers,
        };
        let Some(from) = tpl.plan(e).from else {
            return;
        };
        let mut all = Gathering::default();
        // From more than one, the containers of a name each in a case.
        for from in std::iter::once(from).chain(tpl.plan(e).more_from().iter().copied()) {
            let first = all.found.len();
            // One of several may gather nothing.
            all.sure = 0;
            let (at, _, _) = self.resolve(from, t);
            match at {
                At::Comp(root) => {
                    self.descendants(root, wanted, &mut all);
                    // A container named in a case (`$cc.g`) is gathered from
                    // while the case is shown.
                    if all.found.len() > first
                        && let Some(case) = self.case_naming(from, root)
                    {
                        all.gate(case);
                    }
                }
                At::Iter(s) => {
                    for root in self.root_children(s) {
                        if crate::aggregate::AggregateTree::is_iteration_item(self, root) {
                            continue;
                        }
                        let indexed = matches!(root, Comp::Made(m) if self.is_indexed(m));
                        if indexed || self.collected_as(root).gathered_by(component_type) {
                            self.descend(root, wanted, &mut all);
                        } else {
                            self.descendants(root, wanted, &mut all);
                        }
                    }
                }
                At::Missing => {}
                At::Chosen { .. } => self.fail(Error::Unsupported(
                    "<collect from> cannot be indexed by a cell".into(),
                )),
            }
        }
        let Gathering {
            mut found,
            mut places,
            gates,
            mut counts,
            ..
        } = all;
        // At most `maxNumber`, where no iteration or case decides which: a
        // stand-in for every iteration keeps all, so every build's are among
        // them.
        if gates.is_empty()
            && counts.is_empty()
            && found
                .iter()
                .all(|&f| self.enclosing_repeats(self.template_of(f)).is_empty())
        {
            let ty = tpl.row(e).component_type;
            found.truncate(ty.gathered(&tpl.plan(e).props, found.len()));
            places.truncate(found.len());
        }
        let varies = !gates.is_empty() || !counts.is_empty();
        self.check_gathered_count(t, e, &found, varies);
        let copies: Vec<Comp> = found
            .iter()
            .map(|&f| {
                let ty = self.collected_as(f);
                match ty == component_type || ty.built_on(component_type) {
                    true => {
                        let copy = self.copy_of(f, t);
                        // One of a list has rows of its own over its entries.
                        let rows = self.rows_of(copy, t, &[], &[]);
                        if let (Comp::Made(m), false) = (copy, rows.is_empty()) {
                            self.g.made[m as usize].children = rows;
                        }
                        copy
                    }
                    false if component_type.wraps_gathered_text() => {
                        self.paragraph_of(f, t, component_type)
                    }
                    false => self.value_of_row(f, t, component_type),
                }
            })
            .collect();
        for (&copy, &f) in copies.iter().zip(&found) {
            self.copy_origin.insert(copy, f);
            // The collect's style, where its source writes none (#2983).
            self.collect_style(copy, f, (t, e));
            let Comp::Elem(ft, fe) = f else {
                continue;
            };
            for flag in c
                .plans
                .collect_flags(c.dast, (ft, fe), (t, e), self.component_type(copy))
            {
                let s = self.slot(copy, flag.port);
                let def = match flag.of {
                    None => Def::Const(Known::of(1.0)),
                    Some(of) => Def::op(
                        GraphOp::Spec(OpSpec::Max),
                        vec![self.slot(f, flag.own), self.g.port(t, e, of)],
                    ),
                };
                self.set(s, def);
                if let Some(spares) = flag.spares {
                    self.entry_flags.push((copy, s, spares));
                }
            }
        }
        self.elem_children.insert((t, e), copies.clone());
        // The count slots of the repeats whose iterations hold what it
        // gathered, innermost first, each once, after the cases that do.
        let by_index = !counts.is_empty();
        counts.splice(0..0, gates.iter().copied());
        for &f in &found {
            for (rt, re) in self.enclosing_repeats(self.template_of(f)) {
                let ty = self.c.plans.templates[rt.index()].row(re).component_type;
                let pi = ty.count_prop().expect("a repeat has a count");
                let count = self.g.port(rt, re, pi);
                if !counts.contains(&count) {
                    counts.push(count);
                }
            }
        }
        // A `maxNumber` that can change decides how many it gathers when
        // built (#3832).
        let own_type = tpl.row(e).component_type;
        if let Some(pi) = own_type.prop_index("maxNumber")
            && !matches!(
                tpl.plan(e).props.get(pi),
                None | Some(Source::Leaf(Leaf::Const(_)))
            )
        {
            let max = self.g.port(t, e, pi);
            counts.push(max);
            // Read once the collect is built (`Built::structure_settled`).
            self.g.view_reads.push(max);
        }
        // With none, the number gathered is a constant at every count;
        // otherwise a counted value, which reads its repeats' counts.
        let follows = !counts.is_empty();
        let count = self
            .component_type(Comp::Elem(t, e))
            .aggregate_prop(AggOp::Count, Collection::Gathered)
            .expect("a collect counts what it gathers");
        let count = self.g.port(t, e, count);
        let def = if follows {
            self.g.counted.push(count);
            if gates.is_empty() && !by_index {
                let from = found.iter().map(|&f| self.template_of(f)).collect();
                self.g.gathered.push((count, (t, e), from));
            }
            self.reading(&counts, t)
        } else {
            Def::Const(Known::of(copies.len() as f64))
        };
        self.set(count, def);
        // Whether a case is shown cannot read what is gathered from it.
        let mut made = vec![count];
        if !gates.is_empty() {
            for &copy in &copies {
                if let Comp::Made(m) = copy {
                    made.extend((0..self.g.made[m as usize].n_public).map(|p| self.slot(copy, p)));
                }
            }
        }
        // Each is read once the collect is built (`Built::structure_settled`).
        self.g.view_reads.extend(&gates);
        self.g
            .gates
            .extend(gates.into_iter().map(|g| (g, made.clone())));
        let gathered = Gathered {
            copies,
            places,
            follows,
            counts,
        };
        self.collected.insert((t, e), gathered);
    }

    /// Whether the case reference `from` reads `root` in is shown, when it
    /// reads it through one ([`Step::InOption`]).
    fn case_naming(&self, from: RefId, root: Comp) -> Option<GraphNode> {
        let c = self.c;
        let steps = &c.plans.refs[from.index()].steps;
        let b = steps.iter().rev().find_map(|s| match s {
            Step::InOption(b) => Some(*b),
            _ => None,
        })?;
        let (ct, ce) = c.plans.templates[b.index()].parent?;
        self.children(Comp::Elem(ct, ce)).into_iter().find_map(|k| {
            let active = self.component_type(k).gate_prop()?;
            self.children(k)
                .contains(&root)
                .then(|| self.slot(k, active))
        })
    }

    /// Refuses each element that read collect `e` of template `t` as a
    /// fixed count of points ([`GatheredCount`]) where it gathers other than
    /// that many, or as many as a repeat not around it makes, or a case
    /// (`gated`) shows.
    fn check_gathered_count(&mut self, t: TemplateId, e: ElemId, found: &[Comp], gated: bool) {
        let c = self.c;
        let Some(read) = c.plans.gathered_counts.iter().find(|g| g.collect == (t, e)) else {
            return;
        };
        let around = self.enclosing_repeats(t);
        let varies = found.iter().any(|&f| {
            self.enclosing_repeats(self.template_of(f))
                .iter()
                .any(|r| !around.contains(r))
        });
        if gated || varies || found.len() != read.n {
            let context = std::mem::replace(&mut self.context, read.reader);
            self.fail(crate::compile::read::collect_as_points());
            self.context = context;
        }
    }

    /// The type a collect takes `k` for: its own, but a math for a
    /// reference to one that is held as a number or as a point, and for an
    /// entry of a reference to a list of them.
    fn collected_as(&self, k: Comp) -> ComponentType {
        let ty = self.component_type(k);
        let named = |c: Comp| matches!(c, Comp::Made(m) if self.math_refs.contains(&m));
        let of_list = || self.row_of.get(&k).is_some_and(|&(list, _)| named(list));
        match ty == Role::Value.ty() || ty.coords_positions().is_some() {
            true if named(k) || of_list() => Role::MathValue.ty(),
            _ => ty,
        }
    }

    /// Whether `k`, a math a collect of numbers might gather, is a number:
    /// None for coordinates, never one.
    fn is_number(&mut self, k: Comp) -> Option<GraphNode> {
        let ty = self.component_type(k);
        if ty.coords_positions().is_some() {
            return None;
        }
        // A copy that waits for the collects (`<math extend="$c[1]"/>`) has
        // no ports to read yet: placed now, what it names gathered first.
        if let Comp::Elem(t, e) = k
            && self.g.n_ports[t.index()][e.index()] == 0
        {
            let done = std::mem::replace(&mut self.collects_done, true);
            self.place_list_copy(t, e, &mut Vec::new());
            self.collects_done = done;
        }
        let (held, none) = (self.value_node(k), self.missing());
        let inputs = match self.value_type(held) {
            PortType::Math => {
                self.g.maybe_numbers.push((self.context, held));
                vec![held, none, none]
            }
            _ => vec![none, held, none],
        };
        Some(self.op(
            self.template_of(k),
            OpSpec::Sym(SymKind::MathIs { numeric: true }),
            inputs,
        ))
    }

    /// `k` where it is of `component_type`, else its descendants that are
    /// ([`Self::descendants`]). An indexed reference (`$l[$i]`) is placed
    /// first, and gathered while what it names exists (#5039).
    fn descend(&mut self, k: Comp, wanted: Wanted, all: &mut Gathering) {
        let indexed = match k {
            Comp::Made(m) => self.place_indexed(m),
            Comp::Elem(..) => None,
        };
        let (before, sure) = (all.found.len(), all.sure);
        let ty = self.collected_as(k);
        if ty.gathered_by(wanted.ty) {
            if !wanted.numbers || ty.is_always_number() {
                all.take(k);
            } else if let Some(is) = self.is_number(k) {
                // A math, while its value is a number (VALUES-1.8).
                all.take(k);
                all.gate(is);
                all.sure = sure;
            }
        } else if ty.collected_through() {
            self.descendants(k, wanted, all);
            if all.found.len() > before
                && let Some(active) = ty.gate_prop()
            {
                all.gate(self.slot(k, active));
            }
        }
        if all.found.len() > before
            && let Some((p, t)) = indexed
        {
            let (present, of) = self.present(p, t);
            match present {
                Present::Never => {
                    all.found.truncate(before);
                    all.places.truncate(before);
                    all.sure = sure;
                }
                Present::Always => {}
                Present::When(node) => {
                    all.gate(node);
                    all.sure = sure;
                }
            }
            for count in of {
                if !all.counts.contains(&count) {
                    all.counts.push(count);
                }
            }
        }
    }

    /// The descendants of `c` of `component_type`, in document order, not
    /// entering a match; and the cases one of them sits in, by the port that
    /// says whether each is shown, and the lists whose length a value gives,
    /// by that length.
    fn descendants(&mut self, c: Comp, wanted: Wanted, all: &mut Gathering) {
        let (first, sure) = (all.found.len(), all.sure);
        let paragraphs = self.writes_paragraphs(c, wanted.ty);
        // The least a case or an option of `c` holds, one of them shown.
        let mut least: Option<usize> = None;
        let held = self.held_as(c);
        if matches!(held, Held::Iterations(_) | Held::Picks | Held::Unknown) {
            all.any_order = true;
        }
        let mut in_place = false;
        for k in self.children(c) {
            // The value written of a setup's `<_parts>` comes right after it.
            let parts = (self.component_type(k).is_defined_not_shown())
                .then(|| self.children(k).into_iter().next())
                .flatten()
                .filter(|&p| self.component_type(p).gathered_as_parts());
            if std::mem::replace(&mut in_place, parts.is_some()) {
                continue;
            }
            let k = parts.unwrap_or(k);
            // What `$v` shows of a repeat's item is gathered, not the item,
            // which is never drawn (ADR 0144).
            if crate::aggregate::AggregateTree::is_iteration_item(self, k) {
                continue;
            }
            if paragraphs {
                all.take(k);
                continue;
            }
            self.descend(k, wanted, all);
            if matches!(held, Held::Cases { .. } | Held::Picks) {
                let holds = all.sure - sure;
                least = Some(least.map_or(holds, |l| l.min(holds)));
                all.sure = sure;
            }
        }
        all.sure = match held {
            Held::All => all.sure,
            Held::Iterations(n) => sure + n * (all.sure - sure),
            Held::Cases { one_shown: true } => sure + least.unwrap_or(0),
            Held::Cases { one_shown: false } | Held::Picks | Held::Unknown => sure,
        };
        // A list whose length a value gives has a row for each entry it
        // might have: a build gathers those it has.
        if all.found.len() > first
            && let Some(live) = self.live_length(c)
        {
            all.gate(live);
            all.sure = sure;
        }
    }

    /// How many of the children the graph has of `c` a build has.
    fn held_as(&self, c: Comp) -> Held {
        let Comp::Elem(t, e) = c else {
            return Held::All;
        };
        let row = self.c.plans.templates[t.index()].row(e);
        match &row.body {
            Body::Repeat { .. } => {
                let count = row
                    .component_type
                    .count_prop()
                    .and_then(|pi| crate::aggregate::AggregateTree::const_of(self, c, pi));
                Held::Iterations(count.map_or(0, |n| n as usize))
            }
            Body::Choice(cid) => {
                let def = &self.c.plans.choices[cid.index()];
                match def.reactive {
                    true => Held::Cases {
                        one_shown: def.conditions.iter().any(Option::is_none),
                    },
                    false => Held::Picks,
                }
            }
            Body::Collect { .. } => match self.collected.get(&(t, e)) {
                Some(c) if c.fixed() => Held::All,
                _ => Held::Unknown,
            },
            _ => Held::All,
        }
    }

    /// Whether each item of `c` is a paragraph a collect of `wanted` gathers
    /// ([`ComponentType::writes_gathered_paragraphs`]).
    fn writes_paragraphs(&mut self, mut c: Comp, wanted: ComponentType) -> bool {
        let ty = self.component_type(c);
        if !ty.writes_gathered_paragraphs(wanted) {
            return false;
        }
        let unit = ty.prop_index("unit").expect("a lorem's unit");
        // As planned, its defs being made later: a copy's is what it copies
        // has.
        for _ in 0..64 {
            let of = match c {
                Comp::Elem(t, e) => match self.c.plans.templates[t.index()].plan(e).props.get(unit)
                {
                    Some(&Source::Leaf(Leaf::Const(v))) => {
                        return v == crate::program::lorem::Unit::Paragraph.code();
                    }
                    Some(&Source::Flow(Flow::Alias(Arg::Ref(p, _)))) => {
                        match self.resolve(p, t).0 {
                            At::Comp(of) => Some(of),
                            _ => None,
                        }
                    }
                    _ => None,
                },
                Comp::Made(_) => self.copy_origin.get(&c).copied(),
            };
            let Some(of) = of else { return false };
            c = of;
        }
        false
    }

    /// What a collect of paragraphs gathers for `item`, one a `<lorem>`
    /// writes (#5507): a `<p>` (`ty`) holding a copy of it, as the build
    /// makes it.
    fn paragraph_of(&mut self, item: Comp, t: TemplateId, ty: ComponentType) -> Comp {
        let made = self.make(ty, t, ty.prop_defs().len(), MadeKind::Alias);
        let m = Comp::Made(made);
        let held = self.component_type(item).scalar_prop().expect("a text");
        let (held, missing) = (self.slot(item, held), self.missing());
        for pi in 0..ty.prop_defs().len() {
            let s = self.slot(m, pi);
            let text = Some(pi) == ty.prop_index("text");
            self.set(s, Def::Alias(if text { held } else { missing }));
        }
        let text = self.copy_of(item, t);
        self.g.made[made as usize].children = vec![text];
        m
    }

    /// Fail with `otherwise` unless the next compile can give each of the
    /// lists `lists` a live length: one written with its items, or an
    /// extend of one, of a type that has a capped list.
    pub(super) fn need_live_lists(&mut self, lists: &[Comp], otherwise: Error) {
        let mut cap = Vec::new();
        for &c in lists {
            let mut c = c;
            while let Some(&of) = self.copy_origin.get(&c) {
                c = of;
            }
            let ty = self.component_type(c);
            // One with a live length already.
            if ty.live_len().is_some() {
                continue;
            }
            let node = match c {
                Comp::Elem(t, e) => self.c.plans.templates[t.index()].row(e).node,
                Comp::Made(_) => NodeId::NONE,
            };
            if node == NodeId::NONE || !crate::components::values::list::can_be_live(ty) {
                self.fail(otherwise);
                return;
            }
            cap.push(node);
        }
        self.fail(Error::NeedLiveLists {
            cap,
            otherwise: Box::new(otherwise),
        });
    }

    /// The repeats whose iterations enclose template `t`, innermost first.
    fn enclosing_repeats(&self, mut t: TemplateId) -> Vec<(TemplateId, ElemId)> {
        let mut out = Vec::new();
        while let Some((pt, pe)) = self.c.plans.templates[t.index()].parent {
            if matches!(
                self.c.plans.templates[pt.index()].row(pe).body,
                Body::Repeat { .. }
            ) {
                out.push((pt, pe));
            }
            t = pt;
        }
        out
    }

    /// Give point list `e` of template `t` its points: one made point per
    /// item of the list it extends, its coordinates reading the item's
    /// with the walk's label; or copies of the points of the point list
    /// it copies.
    pub(super) fn expand_point_list(&mut self, t: TemplateId, e: ElemId) {
        let plan = self.c.plans.templates[t.index()].plan(e);
        let mut kids = Vec::new();
        match (plan.from, plan.extend) {
            (Some(from), _) => {
                let (items, label) = self.resolve_items(from, t);
                for [x, y] in items {
                    let ty = Role::ListPoint.ty();
                    let pt = self.make(ty, t, ty.prop_defs().len(), MadeKind::Alias);
                    self.made_point(pt, &[x, y], &label);
                    if let Some(rp) = self.c.plans.refs[from.index()].prop {
                        self.count_coords(pt, rp.of, t);
                    }
                    kids.push(Comp::Made(pt));
                }
            }
            (_, Some(p)) => {
                let (at, _, label) = self.resolve(p, t);
                let referent = match at {
                    At::Missing => None,
                    at @ At::Chosen { .. } => {
                        if let Some(w) = self.extended_component(at, p, t, &label) {
                            let (shape, n) = (self.shape(w), self.n_public(w));
                            for k in 1..=shape.list_len(n) {
                                let at = |j| shape.list_slot(n, k, j).map(|pi| self.slot(w, pi));
                                let xy = [at(0), at(1)];
                                let ty = Role::ListPoint.ty();
                                let pt = self.make(ty, t, ty.prop_defs().len(), MadeKind::Alias);
                                self.made_point(pt, &xy, &label);
                                kids.push(Comp::Made(pt));
                            }
                        }
                        None
                    }
                    at => self.single_component(at),
                };
                if let Some(referent) = referent {
                    for orig in self.children(referent) {
                        kids.push(self.copy_of(orig, t));
                    }
                }
            }
            _ => {}
        }
        self.elem_children.insert((t, e), kids);
    }

    /// The holds: every port of a held element is held by its flags but
    /// those that spare it (ADR 0087), and one whose source aliases
    /// another element's port is a copy of it instead, a cell of its own,
    /// the first such of its target and flags, which the others held alike
    /// alias in turn. A port aliasing its own element, a value no
    /// component holds, or an element held by the same flags keeps its
    /// alias; a later source's alias that would not is a copy.
    pub(super) fn holds(&mut self) {
        // Per held element: each flag, the need of its walk, and the table
        // ports it spares.
        type Flags = Vec<(GraphNode, Option<u32>, Vec<u16>)>;
        let mut held_by: FxMap<Comp, Flags> = FxMap::default();
        for (comp, flag, spares) in std::mem::take(&mut self.entry_flags) {
            held_by.entry(comp).or_default().push((flag, None, spares));
        }
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            self.context = self.c.plans.templates[t.index()].row(e).node;
            let hold = &self.c.plans.templates[t.index()].plan(e).hold;
            if hold.is_off() {
                continue;
            }
            let mut flags: Flags = Vec::with_capacity(hold.0.len());
            for by in hold.0.clone() {
                let (flag, need) = match by.flag {
                    HoldFlag::Always => (self.constant(1.0), None),
                    HoldFlag::Ref(p) => {
                        let (flags, _) = self.resolve_ref(p, t, Some(1));
                        let need = self.need;
                        if flags.len() != 1 {
                            self.fail(Error::ArityMismatch {
                                component_type: String::new(),
                                prop: String::new(),
                                expected: 1,
                                got: flags.len(),
                            });
                        }
                        let flag = flags.first().copied().flatten();
                        (self.or_missing(flag), need)
                    }
                    HoldFlag::Own(port) => (self.g.port(t, e, port.index()), None),
                };
                flags.push((flag, need, by.spares));
            }
            if !flags.is_empty() {
                held_by.insert(Comp::Elem(t, e), flags);
            }
        }
        if held_by.is_empty() {
            return;
        }
        let flags_of: FxMap<Comp, Vec<GraphNode>> = held_by
            .iter()
            .map(|(&k, fs)| (k, fs.iter().map(|f| f.0).collect()))
            .collect();
        // The flags that hold port `pi` of element `comp`.
        let types: FxMap<Comp, usize> = held_by
            .keys()
            .map(|&k| (k, self.component_type(k).prop_defs().len()))
            .collect();
        let flags_at = |comp: &Comp, pi: usize| -> Vec<(GraphNode, Option<u32>)> {
            let n_table = types[comp];
            held_by[comp]
                .iter()
                .filter(|(_, _, spares)| !crate::compile::ir::spared(spares, n_table, pi))
                .map(|&(f, need, _)| (f, need))
                .collect()
        };
        // Every held port, in the order a build numbers their
        // slots.
        let mut held: Vec<(GraphNode, Comp, usize)> = Vec::new();
        #[allow(clippy::iter_over_hash_type, reason = "the list is sorted below")]
        for &comp in held_by.keys() {
            let n = match comp {
                Comp::Elem(t, e) => self.g.n_ports[t.index()][e.index()] as usize,
                Comp::Made(_) => self.n_public(comp),
            };
            for pi in 0..n {
                held.push((self.slot(comp, pi), comp, pi));
            }
        }
        held.order_by_key(|h| h.0);
        // Whose a target is: that of the end of its aliases, as the build
        // resolves a reference straight to the port it names (#4557: a
        // `fixed` extend's alias through a reference node to its source's
        // state kept the alias, so the hold held the source).
        let end = |s: &Self, mut target: GraphNode| {
            for _ in 0..s.g.defs.len() {
                match s.g.defs[target.index()] {
                    Def::Alias(next) if next != target => target = next,
                    _ => break,
                }
            }
            target
        };
        let own = |s: &Self, comp: Comp, target: GraphNode| match s.comp_of(end(s, target)) {
            None => true,
            // Held alike only where the flags hold the port it names: a
            // value drawn at its anchor that `fixLocation` holds spares its
            // value (a point's `<label>`).
            Some((owner, tpi)) => {
                owner == comp
                    || (flags_of
                        .get(&owner)
                        .is_some_and(|f| Some(f) == flags_of.get(&comp))
                        && !flags_at(&owner, tpi).is_empty())
            }
        };
        let copy = |target| Def::op(GraphOp::Spec(OpSpec::Copy), vec![target]);
        let mut copies: FxMap<(GraphNode, Vec<GraphNode>), GraphNode> = FxMap::default();
        for (s, comp, pi) in held {
            let flags = flags_at(&comp, pi);
            if flags.is_empty() {
                continue;
            }
            if let Def::Alias(target) = self.g.defs[s.index()]
                && !own(self, comp, target)
            {
                let key = (target, flags.iter().map(|f| f.0).collect());
                let def = match copies.get(&key) {
                    // The cell another element held alike copies it to.
                    // The indexes it reads it through stay its own.
                    Some(&first) => {
                        if let Some(&k) = self.g.read_needs.get(&(s, target)) {
                            self.g.read_needs.insert((s, first), k);
                        }
                        Def::Alias(first)
                    }
                    None => {
                        copies.insert(key, s);
                        copy(target)
                    }
                };
                self.set(s, def);
            }
            for (f, need) in flags {
                self.g.holds.push((s, f));
                if let Some(k) = need {
                    self.g.read_needs.insert((s, f), k);
                }
            }
        }
        for i in 0..self.g.later.len() {
            let (s, Def::Alias(target)) = self.g.later[i] else {
                continue;
            };
            let Some((comp, pi)) = self.comp_of(s) else {
                continue;
            };
            if held_by.contains_key(&comp)
                && !flags_at(&comp, pi).is_empty()
                && !own(self, comp, target)
            {
                self.g.later[i].1 = copy(target);
            }
        }
    }

    /// The position of the scope template `t` is stamped as, as the
    /// graph numbers it: 1 for its one iteration of a repeat, a
    /// case's position, an option's pick.
    pub(super) fn position(&self, t: TemplateId) -> i64 {
        let Some((pt, pe)) = self.c.plans.templates[t.index()].parent else {
            return 0;
        };
        match self.c.plans.templates[pt.index()].row(pe).body {
            Body::Choice(cid) => {
                let def = &self.c.plans.choices[cid.index()];
                let b = def
                    .branches
                    .iter()
                    .position(|&x| x == t)
                    .expect("a branch of its choice");
                if def.reactive {
                    b as i64 + 1
                } else {
                    crate::compile::keys::pick_position(b, 1) as i64
                }
            }
            _ => 1,
        }
    }
}

impl Stamp<'_> {
    /// The graph that keeps where a value in element `e` of template `t` is
    /// drawn, and the port it keeps it in, as the build's; and the body of
    /// the repeat of the graph the value is in, if it is in one.
    fn value_anchors_over(
        &self,
        mut t: TemplateId,
        mut e: ElemId,
    ) -> Option<(TemplateId, ElemId, usize, Option<TemplateId>)> {
        let mut repeated = None;
        loop {
            let tpl = &self.c.plans.templates[t.index()];
            if let Some(list) = tpl.value_anchors(e) {
                return Some((t, e, list, repeated));
            }
            let row = tpl.row(e);
            if let Body::Repeat { template } = row.body
                && row.component_type.repeats_values()
            {
                repeated = repeated.or(Some(template));
            } else if !row.component_type.holds_values_once() {
                return None;
            }
            (t, e) = match row.name_scope {
                up if up != ROOT_SCOPE && up != e => (t, up),
                _ => tpl.parent?,
            };
        }
    }

    /// Make `m`, a `$ref` child naming a list of points whole, a
    /// `<pointList>` of them, each entry's two cells aliasing two of
    /// `targets`, with rows of its own, as the build makes it.
    fn place_point_list(
        &mut self,
        m: u32,
        t: TemplateId,
        targets: &[Option<GraphNode>],
        live: Option<GraphNode>,
        label: &[Coord],
    ) {
        let ty = match live {
            Some(_) => Role::CappedPointValues.ty(),
            None => Role::PointValues.ty(),
        };
        let shape = crate::components::ListShape::new(ty, None);
        let n = ty.prop_defs().len() + shape.list_props(targets.len() / 2);
        self.place_as(m, ty, n);
        let missing = self.missing();
        for pi in 0..n {
            let s = self.slot(Comp::Made(m), pi);
            self.set(s, Def::Alias(missing));
        }
        for (k, pair) in targets.chunks(2).enumerate() {
            for (j, &target) in pair.iter().enumerate() {
                if let Some(pi) = shape.list_slot(n, k + 1, j) {
                    let s = self.slot(Comp::Made(m), pi);
                    let target = self.or_missing(target);
                    self.set(s, Def::Alias(target));
                    self.label(s, target, label);
                }
            }
        }
        if let Some(live) = live {
            if let Some(pi) = ty.live_len() {
                let s = self.slot(Comp::Made(m), pi);
                self.set(s, Def::Alias(live));
            }
            for (k, pi) in shape.hide_slots(n).enumerate() {
                let at = self.constant((k + 1) as f64);
                let past = self.op(t, OpSpec::Lt, vec![live, at]);
                let s = self.slot(Comp::Made(m), pi);
                self.set(s, Def::Alias(past));
            }
        }
        let rows = self.rows_of(Comp::Made(m), t, &[], &[]);
        if !rows.is_empty() {
            self.g.made[m as usize].children = rows;
        }
    }

    /// How many cells an entry of list prop `sel` of `c` is (a list's, a
    /// named sequence's); None for a prop that is no list.
    fn value_list_width(&self, c: Comp, sel: crate::components::PropSel) -> Option<usize> {
        use crate::components::{PropAt, PropSel};
        let shape = self.shape(c);
        // A capped list's live length is a cell: what is past it is no
        // entry, which a made list of its cells would show. So is a choice
        // input's places chosen (`numSelectedIndices`), its list among them,
        // and an answer's responses; a choice input's `choiceTexts` is one
        // per choice.
        let index_type = matches!(
            shape.ty.response(),
            Some(crate::components::ResponseKind::Index(_))
        );
        let full_sequence =
            matches!(sel, PropSel::At(PropAt::Sequence(i)) if shape.sequence_is_full(i));
        // A list with a live length of its own shows as a capped list of
        // its entries, live as long as it is (ADR 0041 decision 2).
        let live = shape.live_of(sel).is_some();
        if shape.ty.scored().is_some() && !live {
            return None;
        }
        if !live && (index_type && !full_sequence || !shape.hide_slots(self.n_public(c)).is_empty())
        {
            return None;
        }
        match sel {
            PropSel::At(PropAt::List) => Some(shape.width()),
            PropSel::At(PropAt::Sequence(i)) => Some(shape.sequence_width(i)),
            _ => None,
        }
    }
}
