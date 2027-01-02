//! A reference walked through the stamped templates, as a build resolves
//! it (`build/expand/resolve.rs`), but in the abstract: one iteration stands for
//! every index into a repeat, a select's every option is built, and the
//! walk is labelled, one coordinate per level of nesting of its target.

use super::*;
use crate::components::derived::Up;

/// Where a walk stands.
#[derive(Debug, Clone)]
pub(super) enum At {
    Comp(Comp),
    /// A stamped template: an iteration of a repeat, an option of a
    /// select, or the template a walk starts in.
    Iter(TemplateId),
    /// Nothing: a box, what is under one, or what the stamping left out.
    Missing,
    /// `$r[$n]`: any of `items`, the one the cell `index` names, read
    /// with `label`.
    Chosen {
        index: Option<GraphNode>,
        label: Label,
        items: Vec<At>,
    },
}

/// Whether what an indexed reference names exists, as a collect that
/// gathers the reference asks (#5039).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::compile) enum Present {
    /// It never does: an index past the end.
    Never,
    /// It does in every build that finds it.
    Always,
    /// While this node holds 1.
    When(GraphNode),
}

/// The nodes a reference names, with the label of a read of them.
type Named = (Vec<Option<GraphNode>>, Label);

/// Stamping, references: a reference walked through the stamped templates in
/// the abstract, as a build resolves it (`build/expand/resolve.rs`).
impl<'c> Stamp<'c> {
    /// Walk plan `p` from template `t`: where it arrives, the port it
    /// names, and the walk's label.
    pub(super) fn resolve(&mut self, p: RefId, t: TemplateId) -> (At, Option<RefProp>, Label) {
        self.walking = p;
        let plan = &self.c.plans.refs[p.index()];
        let src_depth = self.g.depth[t.index()];
        let mut sc = t;
        for _ in 0..plan.hops {
            sc = self.g.parent[sc.index()].expect("a reference's hops stay in the document");
        }
        let mut label = vec![Coord::Keep(0); self.g.depth[sc.index()] as usize];
        let mut cur = At::Iter(sc);
        // This walk's need, apart from that of a walk of an index cell
        // inside it.
        let outer = std::mem::take(&mut self.walk_need);
        for (si, step) in plan.steps.iter().enumerate() {
            let to_iface = matches!(plan.steps.get(si + 1), Some(Step::Iface(..)));
            self.next_elem = matches!(plan.steps.get(si + 1), Some(Step::Elem(_)));
            self.next_option = match plan.steps.get(si + 1) {
                Some(Step::InOption(b)) => Some(*b),
                _ => None,
            };
            self.next_pick = matches!(
                plan.steps.get(si + 1),
                Some(Step::Item(Collection::Picks, _))
            );
            cur = self.step(cur, step, t, src_depth, to_iface, &mut label, true);
            // A walk of an index cell walked another plan.
            self.walking = p;
        }
        let (conds, unstable) = std::mem::replace(&mut self.walk_need, outer);
        self.need = if unstable {
            self.g.needs.push(Need::Unstable);
            Some(self.g.needs.len() as u32 - 1)
        } else if conds.is_empty() {
            None
        } else {
            self.g.needs.push(Need::All(conds));
            Some(self.g.needs.len() as u32 - 1)
        };
        (cur, plan.prop, label)
    }

    /// The walk being resolved enters `count` entries at index `ip`, read
    /// from template `t`: a condition of its need, or for a cell index, no
    /// proof it is stable.
    fn needs_index(&mut self, count: Count, ip: &IndexPlan, t: TemplateId) {
        if let (Some(counts), Count::Node(count)) = (&mut self.index_counts, &count)
            && !counts.contains(count)
        {
            counts.push(*count);
        }
        if ip.is_dynamic() {
            self.walk_need.1 = true;
        } else {
            self.walk_need.0.push(Cond {
                count,
                terms: ip.terms.clone(),
                from: t,
            });
        }
    }

    /// One step of a walk from `cur`, read from template `t`. Over a
    /// `Chosen`, the step applies to every item; the label is pushed once.
    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        cur: At,
        step: &Step,
        t: TemplateId,
        src_depth: u32,
        to_iface: bool,
        label: &mut Label,
        push: bool,
    ) -> At {
        if let At::Chosen {
            index,
            label: index_label,
            items,
        } = cur
        {
            let items = items
                .into_iter()
                .enumerate()
                .map(|(i, item)| {
                    self.step(item, step, t, src_depth, to_iface, label, push && i == 0)
                })
                .collect();
            return At::Chosen {
                index,
                label: index_label,
                items,
            };
        }
        match step {
            Step::Nothing => At::Missing,
            // The pick as one option's: entered by the pick step.
            Step::InOption(_) => cur,
            // A name in a gathered item: in its original, the element of
            // that name planning found for the original's element.
            Step::Named(map) => {
                let At::Comp(mut o) = cur else {
                    return At::Missing;
                };
                while let Some(&f) = self.copy_origin.get(&o) {
                    o = f;
                }
                let Comp::Elem(ot, oe) = o else {
                    return At::Missing;
                };
                match map.iter().find(|&&(t, e, _)| t == ot && e == oe) {
                    Some(&(_, _, child)) => {
                        let tpl = &self.c.plans.templates[ot.index()];
                        if tpl.is_dead(child) || tpl.row(child).component_type.plays(Role::Refused)
                        {
                            At::Missing
                        } else {
                            At::Comp(Comp::Elem(ot, child))
                        }
                    }
                    None => At::Missing,
                }
            }
            Step::Elem(e) => {
                let in_template = match cur {
                    At::Iter(s) => s,
                    At::Comp(c) => self.template_of(c),
                    At::Missing => return At::Missing,
                    At::Chosen { .. } => unreachable!("walked above"),
                };
                let tpl = &self.c.plans.templates[in_template.index()];
                // A box, and what is under one, read as undefined.
                if tpl.is_dead(*e) || tpl.row(*e).component_type.plays(Role::Refused) {
                    At::Missing
                } else {
                    At::Comp(Comp::Elem(in_template, *e))
                }
            }
            Step::Iface(cid, id) => match cur {
                At::Comp(_) => {
                    let def = &self.c.plans.choices[cid.index()];
                    // One only what is boxed names is undefined.
                    let Some(u) = def.used_at.get(id).map(|u| u.index()) else {
                        return At::Missing;
                    };
                    // A select a pick is taken of, in a select of one
                    // option: that option's element, as the build reads it.
                    if self.next_pick
                        && let [b] = def.branches[..]
                        && let Some((_, elems)) = def.iface.get(&def.used[u])
                        && let [x] = elems[..]
                    {
                        if push {
                            label.push(Coord::Reset);
                        }
                        return At::Comp(Comp::Elem(b, x));
                    }
                    // Nor is a choice in error stamped.
                    match self.iface.get(&(*cid, u)) {
                        Some(&w) => At::Comp(Comp::Made(w)),
                        None => At::Missing,
                    }
                }
                _ => At::Missing,
            },
            Step::Iter(ip) | Step::Item(_, ip) => {
                let c = match cur {
                    At::Comp(c) => c,
                    At::Iter(_) => {
                        self.fail(Error::NotIndexable(self.display()));
                        return At::Missing;
                    }
                    _ => return At::Missing,
                };
                // The entries the index reads, and whether one entry
                // stands for entries that differ at other counts.
                // How many there are, for an index a value gives.
                let mut of = None;
                // Where each that a collect gathers can come, where that varies.
                let mut places: Option<Vec<Place>> = None;
                let (entries, varies): (Vec<At>, bool) = match step {
                    Step::Iter(_) => {
                        let Comp::Elem(rt, re) = c else {
                            return At::Missing;
                        };
                        let Body::Repeat { template } =
                            self.c.plans.templates[rt.index()].row(re).body
                        else {
                            return At::Missing;
                        };
                        let entered = self.g.depth[rt.index()] + 1;
                        let coord = index_coord(ip, src_depth, entered);
                        if push {
                            label.push(coord);
                        }
                        // Its own iteration exists wherever it is read.
                        if coord != Coord::Keep(0) {
                            let ty = self.c.plans.templates[rt.index()].row(re).component_type;
                            let pi = ty.count_prop().expect("a repeat has a count");
                            let count = Count::Node(self.g.port(rt, re, pi));
                            of = counted(&count);
                            self.needs_index(count, ip, t);
                        }
                        (vec![At::Iter(template)], true)
                    }
                    Step::Item(Collection::Picks, ip) => {
                        if let Comp::Elem(ct, ce) = c
                            && let Body::Choice(cid) =
                                self.c.plans.templates[ct.index()].row(ce).body
                        {
                            self.needs_index(Count::Picks(cid), ip, t);
                            if let Some(k) = ip.constant_value() {
                                self.g.pick_indexes.push((cid, k, self.walking));
                            }
                        }
                        return self.pick(c, to_iface, label, push);
                    }
                    Step::Item(Collection::Gathered, ip) => {
                        // One gathered from what another gathers, before it.
                        if self.gathering
                            && let Comp::Elem(ct, ce) = c
                            && !self.collected.contains_key(&(ct, ce))
                            && self.collects.contains(&(ct, ce))
                        {
                            self.expand_collect_once(ct, ce);
                            if !self.collected.contains_key(&(ct, ce)) {
                                return At::Missing;
                            }
                        }
                        // An item of a collect, a copy, is not one.
                        let gathered = match c {
                            Comp::Elem(ct, ce) => self.collected.get(&(ct, ce)).cloned(),
                            Comp::Made(_) => None,
                        };
                        let Some(gathered) = gathered else {
                            self.fail(Error::NotIndexable(self.display()));
                            return At::Missing;
                        };
                        let count = match c {
                            Comp::Elem(ct, ce) if gathered.follows => {
                                let count = self
                                    .component_type(Comp::Elem(ct, ce))
                                    .aggregate_prop(AggOp::Count, Collection::Gathered)
                                    .expect("a collect counts what it gathers");
                                Count::Node(self.g.port(ct, ce, count))
                            }
                            _ => Count::Fixed(gathered.copies.len() as u32),
                        };
                        of = counted(&count);
                        self.needs_index(count, ip, t);
                        if !gathered.fixed() {
                            places = Some(gathered.places);
                        }
                        let items = gathered.copies.into_iter().map(At::Comp);
                        (items.collect(), gathered.follows)
                    }
                    Step::Item(Collection::ListPoints | Collection::Items, ip) => {
                        if self.gathering
                            && let Comp::Elem(lt, le) = c
                            && self.point_lists.contains(&(lt, le))
                        {
                            self.expand_point_list_once(lt, le);
                        }
                        // A list of components' items: a copied list of
                        // components among its children its items (LISTS-2.5).
                        let mut kids = Vec::new();
                        let mut todo = self.children(c);
                        todo.reverse();
                        while let Some(k) = todo.pop() {
                            if matches!(step, Step::Item(Collection::Items, _))
                                && self.component_type(k).plays(Role::ItemList)
                            {
                                let mut more = self.children(k);
                                more.reverse();
                                todo.extend(more);
                            } else {
                                kids.push(k);
                            }
                        }
                        let points: Vec<At> = kids.into_iter().map(At::Comp).collect();
                        // One over iterations: its one item stands for
                        // every iteration's, as many as its count.
                        let over = match c {
                            Comp::Elem(rt, re) => {
                                let row = self.c.plans.templates[rt.index()].row(re);
                                matches!(row.body, Body::Repeat { .. })
                                    .then(|| row.component_type.count_prop())
                                    .flatten()
                                    .map(|pi| Count::Node(self.g.port(rt, re, pi)))
                            }
                            Comp::Made(_) => None,
                        };
                        let varies = over.is_some();
                        let count = over.unwrap_or(Count::Fixed(points.len() as u32));
                        of = counted(&count);
                        self.needs_index(count, ip, t);
                        (points, varies)
                    }
                    Step::Item(..) => unreachable!("planning indexes no other collection"),
                    _ => unreachable!(),
                };
                if ip.is_dynamic() {
                    // The index cell's own walk, with its own label.
                    let p = self.walking;
                    let (index, label) = self.dynamic_index(ip, t);
                    if let (Some(index), Some((n, live))) = (index, of) {
                        self.g.value_indexes.push((index, n, live, p));
                    }
                    return At::Chosen {
                        index,
                        label,
                        items: entries,
                    };
                }
                // One iteration stands for every iteration: at each, its
                // own item (`over_items`).
                let by_position = !varies
                    && matches!(step, Step::Item(..))
                    && ip
                        .terms
                        .iter()
                        .any(|x| matches!(x, IndexTerm::Iter(_) | IndexTerm::Holding(_)));
                if by_position {
                    if let Some(j) = self.items.at {
                        return entries.get(j).cloned().unwrap_or(At::Missing);
                    }
                    self.items.count = self.items.count.max(entries.len());
                }
                let k = self.index_value(ip, t);
                // What is gathered from cases, or from iterations, may be any
                // that can come at the index: which, only a build knows. So
                // it is any of them.
                if let Some(places) = &places {
                    let at = ip.constant_value().map(|k| k.max(1) as usize - 1);
                    let any: Vec<&At> = entries
                        .iter()
                        .zip(places)
                        .filter(|(_, p)| at.is_none_or(|at| p.can_be(at)))
                        .map(|(entry, _)| entry)
                        .collect();
                    self.items.count = self.items.count.max(any.len());
                    let j = self.items.at.unwrap_or(0).min(any.len().saturating_sub(1));
                    return any.get(j).copied().cloned().unwrap_or(At::Missing);
                }
                let item = match abstract_index(entries.len(), k, varies) {
                    Some(j) => entries[j].clone(),
                    None => At::Missing,
                };
                // An entry of a list whose length is live: nothing while
                // the index passes it (#4378), as a build has it.
                let gate = match (step, self.live_len_of(&At::Comp(c))) {
                    (Step::Item(Collection::Items, _), Some(pi))
                        if ip.constant_value().is_some() =>
                    {
                        let live = self.slot(c, pi);
                        let k = self.constant(k as f64);
                        let over = self.op(t, OpSpec::Lt, vec![live, k]);
                        let one = self.constant(1.0);
                        let index = self.op(t, OpSpec::Add, vec![over, one]);
                        Some(index)
                    }
                    _ => None,
                };
                match gate {
                    Some(index) => At::Chosen {
                        index: Some(index),
                        label: Label::new(),
                        items: vec![item, At::Missing],
                    },
                    None => item,
                }
            }
        }
    }

    /// A dynamic index read from template `t`: its one cell, with that
    /// cell's walk's label; or the sum of its cells and literals, a node
    /// of `t` reading each cell with its label, as a build sums them
    /// (`Expander::dynamic_index`).
    fn dynamic_index(&mut self, ip: &IndexPlan, t: TemplateId) -> (Option<GraphNode>, Label) {
        if let [IndexTerm::Cell(cell, false)] = ip.terms[..] {
            return self.resolve_one(cell, t);
        }
        // The sum so far, and the label its reader reads it with: a cell's
        // walk's for the first cell, none for a node of `t`.
        let mut index: Option<(GraphNode, Label)> = None;
        let mut k = 0i64;
        for term in &ip.terms {
            match term {
                IndexTerm::Cell(cell, neg) => {
                    let (node, label) = self.resolve_one(*cell, t);
                    let node = self.or_missing(node);
                    // A cell subtracted first is subtracted from 0.
                    let first = match (index.take(), neg) {
                        (None, true) => Some((self.constant(0.0), Label::new())),
                        (first, _) => first,
                    };
                    let op = if *neg { OpSpec::Sub } else { OpSpec::Add };
                    index = Some(match first {
                        None => (node, label),
                        Some((a, a_label)) => {
                            let s = self.op(t, op, vec![a, node]);
                            self.label(s, a, &a_label);
                            self.label(s, node, &label);
                            (s, Label::new())
                        }
                    });
                }
                IndexTerm::Const(c) => k += c,
                IndexTerm::Iter(_) | IndexTerm::Holding(_) => {
                    unreachable!("planning refuses an iteration's position beside a cell")
                }
            }
        }
        let (mut index, mut label) = index.expect("a dynamic index reads a cell");
        if k != 0 {
            let c = self.constant(k as f64);
            let s = self.op(t, OpSpec::Add, vec![index, c]);
            self.label(s, index, &label);
            (index, label) = (s, Label::new());
        }
        (Some(index), label)
    }

    /// The value of a literal index read from template `t`: its literals
    /// and the positions of the iterations it names.
    fn index_value(&self, ip: &IndexPlan, t: TemplateId) -> i64 {
        let position = |hops: u32| {
            let mut s = t;
            for _ in 0..hops {
                s = self.g.parent[s.index()].expect("an index's hops stay in the document");
            }
            self.position(s)
        };
        let mut total = 0;
        for term in &ip.terms {
            total += match term {
                IndexTerm::Const(c) => *c,
                IndexTerm::Iter(hops) => position(*hops),
                IndexTerm::Holding(h) => h.of(position(h.hops)),
                IndexTerm::Cell(..) => unreachable!("a cell index is a choose"),
            };
        }
        total
    }

    /// `$s[k]` on select `c`, every option built: the select itself before
    /// an interface name, else the stand-in for a whole pick, reset.
    fn pick(&mut self, c: Comp, to_iface: bool, label: &mut Label, push: bool) -> At {
        if to_iface {
            return At::Comp(c);
        }
        if push {
            label.push(Coord::Reset);
        }
        let Comp::Elem(t, e) = c else {
            return At::Missing;
        };
        let Body::Choice(cid) = self.c.plans.templates[t.index()].row(e).body else {
            return At::Missing;
        };
        // The pick as one option's (a copy of a pick of a select of
        // several, #3894): that option's template.
        if let Some(b) = self.next_option {
            return At::Iter(b);
        }
        // An element of a pick of a select of one option: that option's,
        // in whichever pick (a cloned pick's content, #3894).
        if self.next_elem
            && let [b] = self.c.plans.choices[cid.index()].branches[..]
        {
            return At::Iter(b);
        }
        if let Some(&w) = self.picks.get(&cid) {
            return At::Comp(Comp::Made(w));
        }
        // Any option may be this pick, so what a whole pick names must not
        // depend on which (ADR 0014).
        let branches = self.c.plans.choices[cid.index()].branches.clone();
        let mut members: Vec<Option<Comp>> = branches
            .iter()
            .map(|&b| match self.wrapped(b)[..] {
                [one] => Some(one),
                _ => None,
            })
            .collect();
        let of_one_type = |s: &Self, members: &[Option<Comp>]| {
            let mut types = members.iter().map(|m| m.map(|m| s.component_type(m)));
            let first = types.next().flatten();
            first.is_some() && types.all(|ty| ty == first)
        };
        // A group of one stands for the one it holds (CHOICES-1.5, #3668),
        // as the build has it: beside a component of its type, or where
        // every option holds such a group (one extending another, #5513).
        // One that writes a `hide` does not: its hide would be lost.
        let whole = of_one_type(self, &members);
        let mut held = members.clone();
        for m in held.iter_mut().flatten() {
            while self.component_type(*m).stands_for_its_one()
                && !self.writes(*m, "hide")
                && let [one] = self.shown_children(*m)[..]
            {
                *m = one;
            }
        }
        if !whole || of_one_type(self, &held) {
            members = held;
        }
        let alike = of_one_type(self, &members);
        let first = members.first().copied().flatten();
        let Some(first) = first.filter(|_| alike) else {
            self.fail(Error::UnsupportedFor { reason: "wholePick", message: format!(
                "'${}' names a whole pick, so every option must hold one component, all of one type: name the content and use $s[k].name",
                self.display()
            ) });
            return At::Missing;
        };
        let members: Vec<Comp> = members.into_iter().flatten().collect();
        let w = self.stand_in(self.component_type(first), t, members, Some(c));
        self.stand_in_sources(w, None, None);
        self.picks.insert(cid, w);
        At::Comp(Comp::Made(w))
    }

    /// The one component a walk names as a whole: an iteration's or an
    /// option's only component. None when it names none.
    pub(super) fn single_component(&mut self, at: At) -> Option<Comp> {
        match at {
            At::Comp(c) => Some(c),
            At::Iter(s) => match self.wrapped(s)[..] {
                [one] => Some(one),
                ref comps => {
                    let n = comps.len();
                    self.fail(Error::AmbiguousIteration(self.display(), n));
                    None
                }
            },
            At::Missing => {
                self.fail(Error::UnknownName(self.display()));
                None
            }
            At::Chosen { .. } => {
                self.fail(Error::UnsupportedFor { reason: "changingIndex", message: format!(
                    "'${}' names a component by a cell, which only a value can be read through: name a prop of it",
                    self.display()
                ) });
                None
            }
        }
    }

    /// The component `at`, which the `extend` planned as `p` names from
    /// template `t`, is; by an index from a value, a stand-in for whichever
    /// item it is, as the build has it.
    pub(super) fn extended_component(
        &mut self,
        at: At,
        p: RefId,
        t: TemplateId,
        label: &Label,
    ) -> Option<Comp> {
        if !matches!(at, At::Chosen { .. }) {
            return self.single_component(at);
        }
        if let Some(&w) = self.extend_stand_ins.get(&(p, t)) {
            return w;
        }
        let own = self.c.plans.extended_as(p);
        let w = match self.chosen_component(at, label, t, None, own) {
            At::Missing => None,
            at => self.single_component(at),
        };
        self.extend_stand_ins.insert((p, t), w);
        if self.stand_ins_done {
            self.index_stand_in_sources();
        }
        w
    }

    /// The stand-in for whichever of the items of `at`, a `Chosen` read
    /// from template `t` with `label`, its index names, made for `owner`;
    /// `at` itself where the build makes none (`chosen_component` there).
    pub(super) fn chosen_component(
        &mut self,
        at: At,
        label: &Label,
        t: TemplateId,
        owner: Option<Comp>,
        own: Option<ComponentType>,
    ) -> At {
        let At::Chosen {
            index,
            label: index_label,
            items,
        } = at
        else {
            return at;
        };
        let mut members = Vec::with_capacity(items.len());
        for item in &items {
            if matches!(item, At::Missing | At::Chosen { .. }) {
                members.clear();
                break;
            }
            match self.single_component(item.clone()) {
                Some(c) => members.push(c),
                None => return At::Missing,
            }
        }
        let ty = members.first().map(|&m| self.component_type(m));
        let Some(ty) = ty.filter(|&ty| {
            // An `extend`'s holds what it shows itself.
            (owner.is_none() || crate::components::types::chosen_by_index(ty))
                && members.iter().all(|&m| self.component_type(m) == ty)
        }) else {
            return At::Chosen {
                index,
                label: index_label,
                items,
            };
        };
        let lens: Vec<usize> = members
            .iter()
            .map(|&m| self.shape(m).list_len(self.n_public(m)))
            .collect();
        let shape = self.shape(members[0]);
        let same = members.iter().all(|&m| self.shape(m) == shape);
        let one_len = same && lens.iter().all(|&n| n == lens[0]);
        let any = shape.any_length().filter(|_| same);
        let w = match any.filter(|_| !(one_len && own == Some(ty))) {
            // A list, as long as whichever it is.
            Some(ty) => {
                let longest = lens.iter().copied().max().unwrap_or(0);
                let n = ty.prop_defs().len() + ty.list_props(longest);
                let w = self.make(ty, t, n, MadeKind::StandIn { members });
                self.g.made[w as usize].owner = owner;
                w
            }
            None if one_len => self.stand_in(ty, t, members, owner),
            None => {
                return At::Chosen {
                    index,
                    label: index_label,
                    items,
                };
            }
        };
        let index = self.or_missing(index);
        self.index_stand_ins
            .push((w, index, index_label, label.clone()));
        At::Comp(Comp::Made(w))
    }

    /// The one node plan `p` names from template `t`, None for the missing
    /// value, and the label of a read of it.
    pub(super) fn resolve_one(&mut self, p: RefId, t: TemplateId) -> (Option<GraphNode>, Label) {
        let (nodes, label) = self.resolve_ref(p, t, Some(1));
        match nodes[..] {
            [one] => (one, label),
            _ => (None, label),
        }
    }

    /// The nodes plan `p` names from template `t`, None for a missing one,
    /// and the label of a read of them.
    pub(super) fn resolve_ref(
        &mut self,
        p: RefId,
        t: TemplateId,
        expected: Option<usize>,
    ) -> (Vec<Option<GraphNode>>, Label) {
        self.over_items(t, &|this| {
            let (at, prop, label) = this.resolve(p, t);
            this.port_targets(p, at, prop, label, t, expected)
        })
    }

    /// [`Self::over_items`] of one value: a list is made only where it is
    /// one of several, as few references are.
    pub(super) fn over_items_one(
        &mut self,
        t: TemplateId,
        read: &dyn Fn(&mut Self) -> (Option<GraphNode>, Label),
    ) -> (Option<GraphNode>, Label) {
        let outer = std::mem::take(&mut self.items);
        let one = read(self);
        let Items { at, count } = std::mem::replace(&mut self.items, outer);
        if at.is_some() || count < 2 {
            return one;
        }
        let (nodes, label) = self.over_items(t, &|this| {
            let (node, label) = read(this);
            (vec![node], label)
        });
        (nodes[0], label)
    }

    /// What `read` names from template `t`, with the label of a read of it.
    /// Where it names one of several things written one by one by the
    /// position of an iteration (the item of a `<repeat>` over a
    /// `<collect>`), the one iteration that stands for every iteration
    /// reads the first: each value it names is any of theirs, the others'
    /// its definitions in later iterations. Without them, what only a
    /// later one reads would be taken as read by nothing (ADR 0123).
    pub(super) fn over_items(&mut self, t: TemplateId, read: &dyn Fn(&mut Self) -> Named) -> Named {
        let outer = std::mem::take(&mut self.items);
        let (mut nodes, label) = read(self);
        let Items { at, count } = std::mem::take(&mut self.items);
        if at.is_some() || count < 2 {
            self.items = outer;
            return (nodes, label);
        }
        let (walking, need) = (self.walking, self.need);
        let mut others: Vec<Vec<(GraphNode, Label)>> = vec![Vec::new(); nodes.len()];
        for at in 0..count {
            self.items = Items {
                at: Some(at),
                count: 0,
            };
            let (found, to) = read(self);
            for (i, n) in found.into_iter().enumerate() {
                // A longer list's entries past the first's, with its last.
                let i = i.min(nodes.len().saturating_sub(1));
                if let (Some(n), Some(others)) = (n, others.get_mut(i))
                    && nodes[i] != Some(n)
                    && !others.iter().any(|(o, _)| *o == n)
                {
                    others.push((n, to.clone()));
                }
            }
        }
        self.items = outer;
        (self.walking, self.need) = (walking, need);
        if others.iter().all(Vec::is_empty) {
            return (nodes, label);
        }
        for (node, others) in nodes.iter_mut().zip(others) {
            let first = self.or_missing(*node);
            let any = self.value(t, Def::Alias(first));
            self.label(any, first, &label);
            for (n, to) in others {
                self.g.later.push((any, Def::Alias(n)));
                self.label(any, n, &to);
            }
            *node = Some(any);
        }
        (nodes, Label::new())
    }

    /// `targets_of`, then plan `p`'s entry steps on the nodes the port
    /// holds (ADR 0041), as a build takes them: what a reference to a port
    /// names, and the label of a read of it.
    pub(super) fn port_targets(
        &mut self,
        p: RefId,
        at: At,
        prop: Option<RefProp>,
        label: Label,
        t: TemplateId,
        expected: Option<usize>,
    ) -> (Vec<Option<GraphNode>>, Label) {
        let case_of = match at {
            At::Comp(Comp::Made(w)) if self.c.counts_a_case(p) => self.g.made[w as usize].owner,
            _ => None,
        };
        let entry = match at {
            At::Comp(Comp::Elem(rt, e)) if rt == t => self.c.plans.entry_read_through(p, t, e),
            _ => None,
        };
        let (mut nodes, mut label) = self.port_targets_of(p, at, prop, label, t, expected);
        let written_at = self.c.plans.refs[p.index()].node;
        if self.c.plans.credit_refs.contains_key(&written_at)
            && let [Some(value)] = nodes[..]
        {
            self.g.credits.push((value, written_at));
        }
        // A property of an entry: nothing while the entry isn't there.
        if let Some(q) = entry {
            (nodes, label) = self.while_present(q, nodes, label, t);
        }
        // How many a list that a case holds has: none while no case is
        // shown.
        if let Some(cc) = case_of
            && let Some(choice) = self.component_type(cc).choice_prop()
        {
            let choice = self.slot(cc, choice);
            let one = self.constant(1.0);
            let shown = self.op(t, OpSpec::Min, vec![choice, one]);
            self.label(shown, choice, &label);
            for node in nodes.iter_mut().flatten() {
                *node = self.choose_over(shown, &[], &[*node], &label, false, t);
            }
            label = Label::new();
        }
        // An answer's response, or a list entry's flag, as no request
        // reaches back to it (`Plans::read_only`), as a build makes it.
        let Some(op) = self.c.plans.read_only(p) else {
            return (nodes, label);
        };
        for node in nodes.iter_mut().flatten() {
            *node = self.shown(op, *node, &label, t);
        }
        (nodes, Label::new())
    }

    /// `nodes`, read with `label`, while what plan `q` names is there;
    /// nothing while it isn't (#4378), as a build makes them.
    fn while_present(
        &mut self,
        q: RefId,
        mut nodes: Vec<Option<GraphNode>>,
        label: Label,
        t: TemplateId,
    ) -> (Vec<Option<GraphNode>>, Label) {
        match self.present(q, t).0 {
            Present::Always => (nodes, label),
            Present::Never => (vec![None; nodes.len()], label),
            Present::When(there) => {
                for node in nodes.iter_mut().flatten() {
                    *node = self.choose_over(there, &[], &[*node], &label, false, t);
                }
                (nodes, Label::new())
            }
        }
    }

    /// What `node`, read with `label`, holds, through `op`, where no
    /// request reaches back to it, and the expression it stands for, if it
    /// stands for one.
    fn shown(&mut self, op: OpSpec, node: GraphNode, label: &Label, t: TemplateId) -> GraphNode {
        let expr = self.expr_target(node).filter(|&e| e != node);
        let shown = self.op(t, op, vec![node]);
        self.label(shown, node, label);
        let kind = self.value_type(node);
        if kind != PortType::Num {
            self.g.typed.push((shown, kind.value_type()));
        }
        if let Some(expr) = expr {
            let expr = self.shown(op, expr, label, t);
            self.chosen_exprs.insert(shown, expr);
        }
        shown
    }

    fn port_targets_of(
        &mut self,
        p: RefId,
        at: At,
        prop: Option<RefProp>,
        label: Label,
        t: TemplateId,
        expected: Option<usize>,
    ) -> (Vec<Option<GraphNode>>, Label) {
        let Some(then) = self.c.plans.refs[p.index()].then else {
            return self.value_targets(p, at, prop, label, t, expected);
        };
        // A generated entry's hide: false (#4378).
        if then.hide {
            let s = self.constant(0.0);
            // None past the live end of a list, as a build has it (#4378).
            let k = self.c.plans.refs[p.index()]
                .entries
                .first()
                .and_then(|e| e.index.constant_value());
            let s = self.gated(at, k, s, &Label::new(), t);
            return (vec![Some(s)], Label::new());
        }
        // A generated entry's function symbols, the default's.
        if let Some(k) = then.words {
            let text = self.c.plans.entry_words[usize::from(k)].expect("kept with the plan");
            return (vec![Some(self.constant(text.index() as f64))], Label::new());
        }
        // An ordered entry's own hide or hidden: its cell of the list's
        // own-hide or hide sequence (#2982).
        if let Some(which) = then.entry_hide {
            let k = self.c.plans.refs[p.index()]
                .entries
                .first()
                .and_then(|e| e.index.constant_value())
                .and_then(|k| usize::try_from(k).ok());
            let node = self.single_component(at.clone()).and_then(|c| {
                let (shape, n) = (self.shape(c), self.n_public(c));
                let pi = k.and_then(|k| match which {
                    EntryHide::Hidden => shape.row_hide_slot(n, k),
                    EntryHide::Own => k
                        .checked_sub(1)
                        .and_then(|i| shape.own_hide_slots(n).nth(i)),
                })?;
                Some(self.slot(c, pi))
            });
            // Hidden with what is around the list too (LISTS-2.7).
            if matches!(which, EntryHide::Hidden)
                && let (Some(own), At::Comp(c)) = (node, &at)
                && let Some(hidden) = RefProp::named(self.component_type(*c), "hidden")
                && let ([Some(list)], _) = {
                    let (nodes, l) =
                        self.value_targets(p, at.clone(), Some(hidden), Label::new(), t, None);
                    (nodes.try_into().unwrap_or([None]), l)
                }
            {
                let s = self.op(t, OpSpec::Max, vec![own, list]);
                self.label(s, own, &label);
                let s = self.gated(at.clone(), k.map(|k| k as i64), s, &Label::new(), t);
                return (vec![Some(s)], Label::new());
            }
            if let Some(own) = node
                && self.live_len_of(&at).is_some()
            {
                let s = self.gated(at.clone(), k.map(|k| k as i64), own, &label, t);
                return (vec![Some(s)], Label::new());
            }
            return (vec![node], label);
        }
        // A math's text or LaTeX after its prop (#4417): the text of the
        // one value the plan reaches, as a `<math>`'s with no display
        // settings of its own.
        // The coordinates of a point whose count follows a value: the tuple
        // of those it has (#2989).
        let coords = prop.and_then(|prop| self.made_coords(p, &at, prop, label.clone(), t));
        // An entry of a list shows by the list's display settings, as they
        // change, as a build reads them.
        let of_list = match &at {
            At::Comp(c) if !self.c.plans.refs[p.index()].entries.is_empty() => Some(*c),
            _ => None,
        };
        let of_component = match &at {
            At::Comp(c) if !prop.is_some_and(|rp| rp.of.prop_is_integer(&rp.name())) => Some(*c),
            _ => None,
        };
        let (nodes, label) = match coords {
            Some((kind, inputs, label)) => {
                let inputs: Vec<GraphNode> =
                    inputs.into_iter().map(|n| self.or_missing(n)).collect();
                let s = self.op(t, OpSpec::Sym(kind), inputs.clone());
                for n in inputs {
                    self.label(s, n, &label);
                }
                (vec![Some(s)], Label::new())
            }
            None => self.value_targets(p, at, prop, label, t, None),
        };
        let missing = self.missing();
        // A boolean's text: `true` or `false` (#4378).
        if then.boolean {
            let [Some(one)] = nodes[..] else {
                return (vec![None], label);
            };
            let spec = OpSpec::Sym(SymKind::Join {
                n: 1,
                kinds: 0,
                booleans: true,
                writes: false,
            });
            let s = self.op(t, spec, vec![one]);
            self.label(s, one, &label);
            return (vec![Some(s)], Label::new());
        }
        let nan = self.constant(f64::NAN);
        let (expr, node) = match nodes[..] {
            [Some(one)] if one != missing => {
                // Its expression where it is a math cell, a blank where the
                // cell holds none (VALUES-1.3), else its number.
                match self.value_type(one) {
                    PortType::Math if then.number => (one, one),
                    PortType::Math => (one, missing),
                    // The expression it stands for, where it has one
                    // (an angle's `radians` of a symbol).
                    _ => (self.expr_target(one).unwrap_or(nan), one),
                }
            }
            // A point's coordinates: the tuple of them.
            [_, _, ..] if nodes.iter().all(|n| n.is_some()) => {
                let xs: Vec<GraphNode> = nodes.iter().flatten().copied().collect();
                let n = crate::limits::byte(xs.len());
                let tuple = self.op(t, OpSpec::Sym(SymKind::Tuple { n, kinds: 0 }), xs);
                (tuple, nan)
            }
            _ => return (vec![None], label),
        };
        // Whether an entry is `true` (#5470).
        if then.whether == Some(Whether::True) {
            let s = self.op(t, OpSpec::Sym(SymKind::IsTrue), vec![expr]);
            self.label(s, expr, &label);
            return (vec![Some(s)], Label::new());
        }
        // Whether a math or a number is a number (#4176).
        if then.whether == Some(Whether::Number) {
            let spec = OpSpec::Sym(SymKind::MathIs { numeric: false });
            let s = self.op(t, spec, vec![expr, node, nan]);
            self.label(s, node, &label);
            // Past the end of a list, no entry to be one, as a build has it
            // (#4378).
            if of_list.is_some() {
                return self.while_present(p, vec![Some(s)], Label::new(), t);
            }
            return (vec![Some(s)], Label::new());
        }
        // A math's number, as a math (#3646).
        if then.number {
            let s = self.op(t, OpSpec::Sym(SymKind::MathNumber), vec![expr, node]);
            self.label(s, node, &label);
            return (vec![Some(s)], Label::new());
        }
        // A value of a type that makes its own text or LaTeX of its
        // expression alone: that type's, not a math's (an atom's
        // `electronConfiguration`, whose text is a configuration's, #5527).
        if of_list.is_none()
            && let Some(op) = prop.and_then(|rp| rp.of.own_text_op(&rp.name(), then.latex))
        {
            let s = self.op(t, op, vec![expr]);
            self.label(s, expr, &label);
            return (vec![Some(s)], Label::new());
        }
        // The settings of the list, not an entry of it, or of the component
        // whose property it is, whose value brings them (`$P.x.text`, a math
        // input's 10 digits, INHERITANCE-1.8).
        let shows_by = of_list.or(of_component);
        let mut inputs = vec![expr, node];
        let mut settings = Vec::new();
        for name in [
            "displayDigits",
            "displayDecimals",
            "displaySmallAsZero",
            "padZeros",
            "avoidScientificNotation",
            "displayBlanks",
        ] {
            let setting = shows_by.and_then(|c| {
                let ty = self.component_type(c);
                match ty.setting_of(name, prop.map(|rp| rp.sel)) {
                    Some(pi) => (pi < self.n_public(c)).then(|| self.slot(c, pi)),
                    None => {
                        let op = crate::components::derived::display_echo(ty, name)?;
                        Some(self.echo_node(At::Comp(c), t, op, 0))
                    }
                }
            });
            settings.extend(setting);
            inputs.push(setting.unwrap_or(nan));
        }
        let spec = OpSpec::Sym(SymKind::MathText {
            latex: then.latex,
            number: false,
            rounded: false,
            plain: false,
        });
        let s = self.op(t, spec, inputs);
        let read = if node == missing { expr } else { node };
        self.label(s, read, &label);
        for setting in settings {
            self.label(s, setting, &label);
        }
        (vec![Some(s)], Label::new())
    }

    /// The live length's position of `at`, a list with one.
    /// Whether each of the first `n` entries of a list is within its live
    /// length, `live`: a node that holds 1 while it is.
    fn entries_within(
        &mut self,
        live: Option<GraphNode>,
        n: usize,
        t: TemplateId,
    ) -> Vec<GraphNode> {
        let one = self.constant(1.0);
        (1..=n)
            .map(|k| match live {
                None => one,
                Some(live) => {
                    let k = self.constant(k as f64);
                    let over = self.op(t, OpSpec::Lt, vec![live, k]);
                    self.op(t, OpSpec::Add, vec![over, one])
                }
            })
            .collect()
    }

    /// Whether what plan `p`, an indexed reference read from template `t`,
    /// names exists, and the counts of what it indexes: a build that finds
    /// more or fewer may find it or not. A build asks the same
    /// (`Builder::present`).
    pub(super) fn present(&mut self, p: RefId, t: TemplateId) -> (Present, Vec<GraphNode>) {
        let walking = self.walking;
        let outer = self.index_counts.replace(Vec::new());
        let (at, prop, label) = self.resolve(p, t);
        let mut all = vec![self.present_at(&at, t)];
        let plan = &self.c.plans.refs[p.index()];
        if !plan.entries.is_empty() && all[0] != Present::Never {
            self.watched_live = (self.live_len_of(&at)).and_then(|pi| match at {
                At::Comp(c) => Some(self.slot(c, pi)),
                _ => None,
            });
            self.entry_watch = Some(Vec::new());
            self.value_targets(p, at, prop, label, t, None);
            all.extend(self.entry_watch.take().unwrap_or_default());
            self.watched_live = None;
        }
        let counts = std::mem::replace(&mut self.index_counts, outer).unwrap_or_default();
        self.walking = walking;
        let mut found = Present::Always;
        for one in all {
            found = match (found, one) {
                (Present::Never, _) | (_, Present::Never) => Present::Never,
                (Present::Always, x) | (x, Present::Always) => x,
                (Present::When(a), Present::When(b)) => {
                    Present::When(self.op(t, OpSpec::Mul, vec![a, b]))
                }
            };
        }
        (found, counts)
    }

    /// Whether `at`, where a walk from template `t` arrived, is anything.
    fn present_at(&mut self, at: &At, t: TemplateId) -> Present {
        let (index, label, items) = match at {
            At::Missing => return Present::Never,
            At::Comp(_) | At::Iter(_) => return Present::Always,
            At::Chosen {
                index,
                label,
                items,
            } => (*index, label.clone(), items.clone()),
        };
        if items.is_empty() {
            return Present::Never;
        }
        let nodes: Vec<GraphNode> = items
            .iter()
            .map(|item| match self.present_at(item, t) {
                Present::Never => self.missing(),
                Present::Always => self.constant(1.0),
                Present::When(node) => node,
            })
            .collect();
        let index = self.or_missing(index);
        Present::When(self.choose_over(index, &label, &nodes, &[], false, t))
    }

    fn live_len_of(&self, at: &At) -> Option<usize> {
        // Only one whose length a value gives, as a build asks.
        let At::Comp(c @ Comp::Elem(t, e)) = at else {
            return None;
        };
        if !self.c.plans.live_length_varies(*t, *e) {
            return None;
        }
        let pi = self.component_type(*c).live_len()?;
        (pi < self.n_public(*c)).then_some(pi)
    }

    /// `s`, read with `label`, while entry `k` is within `at`'s live
    /// length; nothing past it (#4378), as a build gates it. `s` itself
    /// where `at` has none.
    fn gated(
        &mut self,
        at: At,
        k: Option<i64>,
        s: GraphNode,
        label: &Label,
        t: TemplateId,
    ) -> GraphNode {
        let (Some(k), Some(pi), At::Comp(c)) = (k, self.live_len_of(&at), at) else {
            return s;
        };
        let live = self.slot(c, pi);
        let k = self.constant(k as f64);
        let over = self.op(t, OpSpec::Lt, vec![live, k]);
        let one = self.constant(1.0);
        let index = self.op(t, OpSpec::Add, vec![over, one]);
        let missing = self.missing();
        self.choose_over(index, &[], &[s, missing], label, false, t)
    }

    /// The piece `p`'s one index takes of the text `node` holds, as a build
    /// takes it (`Builder::piece_of`); none where it takes none.
    fn piece_of(
        &mut self,
        op: u8,
        node: GraphNode,
        p: RefId,
        label: &Label,
        t: TemplateId,
    ) -> Option<GraphNode> {
        let by = crate::components::derived::pieces_split(op)?;
        let [entry] = &self.c.plans.refs[p.index()].entries[..] else {
            return None;
        };
        let entry = entry.clone();
        Some(self.piece_at(node, &entry, by, label, t))
    }

    /// The piece of the text `node` holds, broken `by`, that `entry`'s
    /// index takes.
    fn piece_at(
        &mut self,
        node: GraphNode,
        entry: &EntryIndex,
        by: crate::program::text_ops::SplitBy,
        label: &Label,
        t: TemplateId,
    ) -> GraphNode {
        let (index, index_label) = if entry.index.is_dynamic() {
            let (index, index_label) = self.dynamic_index(&entry.index, t);
            (self.or_missing(index), index_label)
        } else {
            let k = self.index_value(&entry.index, t);
            (self.constant(k as f64), Label::new())
        };
        let how = self.constant(by.code());
        let s = self.op(t, OpSpec::Sym(SymKind::SplitPiece), vec![node, index, how]);
        self.label(s, node, label);
        self.label(s, index, &index_label);
        s
    }

    /// `port_targets` before a text or LaTeX after the prop.
    pub(super) fn value_targets(
        &mut self,
        p: RefId,
        at: At,
        prop: Option<RefProp>,
        label: Label,
        t: TemplateId,
        expected: Option<usize>,
    ) -> (Vec<Option<GraphNode>>, Label) {
        // An echo (ADR 0124): what the element writes, else its referent's,
        // else the default, read here (ADR 0127).
        if let Some(RefProp { sel, .. }) = prop
            && let Some((op, _)) = sel.derived()
            && crate::components::derived::echo_of(op).is_some()
        {
            let node = self.echo_node(at, t, op, 0);
            if let Some(piece) = self.piece_of(op, node, p, &label, t) {
                return (vec![Some(piece)], Label::new());
            }
            return (vec![Some(node)], label);
        }
        // A style's text prop (ADR 0126, decision 2): one op over its
        // `styleNumber`, and whether it is filled and its sides where its
        // words tell them; the build reads the same ports
        // (`Builder::style_slot`).
        if let Some(RefProp { sel, .. }) = prop
            && let Some((op, _)) = sel.derived()
            && let Some(Up::Style(style)) = crate::components::derived::up_of(op)
        {
            let At::Comp(c @ Comp::Elem(..)) = at else {
                return (vec![Some(self.missing())], label);
            };
            let ty = self.component_type(c);
            let (filled, sides) = crate::style::describe::reads(ty, style);
            let mut inputs = Vec::with_capacity(3);
            for (name, wanted) in [
                ("styleNumber", true),
                ("filled", filled),
                ("numSides", sides),
            ] {
                if !wanted {
                    continue;
                }
                let pi = match name {
                    "styleNumber" => ty.style_prop(),
                    _ => ty.prop_index(name),
                };
                let input = match pi {
                    Some(pi) => self.slot(c, pi),
                    None => self.constant(0.0),
                };
                inputs.push(input);
            }
            let spec = crate::components::derived::DERIVED[op as usize].spec;
            let node = self.op(t, spec, inputs);
            return (vec![Some(node)], label);
        }
        // The tag a component is written as (PROPERTIES-2.3), which reads
        // nothing (`Builder::written_slot`).
        if let Some(RefProp { sel, .. }) = prop
            && let Some((op, _)) = sel.derived()
            && crate::components::derived::up_of(op) == Some(Up::Written)
        {
            let At::Comp(_) = at else {
                return (vec![Some(self.missing())], label);
            };
            let spec = crate::components::derived::DERIVED[op as usize].spec;
            let input = self.constant(0.0);
            let node = self.op(t, spec, vec![input]);
            return (vec![Some(node)], label);
        }
        // A derived prop read up the tree: `hidden`, or the `disabled` of
        // a type with no flag (ADR 0133).
        if let Some(RefProp { sel, .. }) = prop
            && let Some((op, _)) = sel.derived()
            && let Some(up) = crate::components::derived::up_of(op)
            && let At::Comp(Comp::Elem(at_t, at_e)) = at
        {
            let node = self.up_node(t, at_t, at_e, up);
            return (vec![Some(node)], label);
        }
        // A choice's stand-in for what it picks (a case's content) sits in
        // the choice, as the build's picked component does: its
        // `disabled` is read from the choice up (INHERITANCE-1.4).
        if let Some(RefProp { sel, .. }) = prop
            && let Some((op, _)) = sel.derived()
            && crate::components::derived::up_of(op) == Some(Up::Disabled)
            && let At::Comp(Comp::Made(m)) = at
            && let Some(Comp::Elem(ot, oe)) = self.made_owner(m)
        {
            let node = self.up_node_from(t, Some((ot, oe)), Up::Disabled);
            return (vec![Some(node)], label);
        }
        // What reaches no element has no ancestors to read: no `disabled`
        // from one.
        if let Some(RefProp { sel, .. }) = prop
            && let Some((op, _)) = sel.derived()
            && crate::components::derived::up_of(op) == Some(Up::Disabled)
        {
            return (vec![Some(self.constant(0.0))], label);
        }
        // A derived prop: its operator over the props it reads, made here
        // (ADR 0127).
        if let Some(RefProp { of, sel }) = prop
            && let Some((op, parts)) = sel.derived()
        {
            let mut inputs = Vec::with_capacity(parts.len());
            for &k in parts {
                let part = RefProp::of(of, PropSel::At(PropAt::Position(k as usize)));
                let (nodes, _) = self.targets_of(at.clone(), Some(part), label.clone(), t, Some(1));
                match nodes.first().copied().flatten() {
                    Some(n) => inputs.push(n),
                    None => return (vec![None], label),
                }
            }
            // What the containers around it write, as the build reads it
            // (`Expand::settings_around`, #3214).
            if let At::Comp(c) = at
                && let Some(around) = self.settings_around(c)
            {
                let ty = self.component_type(c);
                let read = inputs.clone();
                for (k, setting, other) in
                    crate::components::derived::filled_by_container(op, ty, &around)
                {
                    let mut fill = self.constant(around.fixed[setting]);
                    for x in around.live(setting) {
                        let ty = self.component_type(x);
                        if let Some(op) = crate::components::derived::setting_echo(ty, setting) {
                            let held = self.echo_node(At::Comp(x), t, op, 0);
                            fill = self.op(t, OpSpec::NanTo, vec![held, fill]);
                        }
                    }
                    if let Some(other) = other {
                        let [zero, one] = [0.0, 1.0].map(|v| self.constant(v));
                        let given = self.op(t, OpSpec::Mul, vec![read[other], zero]);
                        let free = self.op(t, OpSpec::NanTo, vec![given, one]);
                        let some = self.op(t, OpSpec::Mul, vec![fill, free]);
                        fill = self.op(t, OpSpec::Div, vec![some, free]);
                    }
                    inputs[k] = self.op(t, OpSpec::NanTo, vec![read[k], fill]);
                }
            }
            // A matrix's rows or columns with two indices: the entry of the
            // matrix itself they name.
            let entries = self.c.plans.refs[p.index()].entries.clone();
            if let Some(cols) = crate::components::derived::matrix_line(op)
                && let [a, b] = &entries[..]
            {
                let (mut nodes, mut label) = (vec![Some(inputs[0])], label);
                for entry in if cols { [b, a] } else { [a, b] } {
                    (nodes, label) = self.entry_of(&nodes, entry, label, t);
                    self.walking = p;
                }
                return (nodes, label);
            }
            let spec = crate::components::derived::indexed_spec(op, entries.len());
            let node = self.op(t, spec, inputs);
            if let Some(piece) = self.piece_of(op, node, p, &label, t) {
                return (vec![Some(piece)], Label::new());
            }
            if crate::components::derived::indexed_in_handle(op) {
                // A derived prop that holds a math is one, as a build
                // types its slot (`derived`): its first entry is inside
                // that math (`$m.list[2]`, #2987).
                let held_math = crate::components::derived::holds(op) == 1;
                let (mut nodes, mut label) = (vec![Some(node)], label);
                for (i, entry) in entries.iter().enumerate() {
                    (nodes, label) = if i == 0 && held_math && entry.in_handle() {
                        self.entry_in_math(node, entry, label, t)
                    } else {
                        self.entry_of(&nodes, entry, label, t)
                    };
                    self.walking = p;
                }
                return (nodes, label);
            }
            return (vec![Some(node)], label);
        }
        // A number display setting a reference names (`$m.displayDigits`),
        // where its referent leaves it not given,
        // reads as the type's default, as the current core's (#2984). The
        // settings a reader takes from a sole child or a function
        // (`ref_setting`), a plan the compile spells, read it not given,
        // to go on down the chain.
        if let Some(RefProp {
            of,
            sel: PropSel::At(PropAt::Position(i)),
        }) = prop
            && !self.c.plans.refs[p.index()].is_spelled()
            && self.c.plans.refs[p.index()].entries.is_empty()
            && let Some(default) = crate::components::display_default(of, i)
        {
            // An absent setting (none written, none taken) has no node:
            // on a component, the default itself.
            let on_component = matches!(at, At::Comp(_));
            let (nodes, label) = self.targets_of(at, prop, label, t, expected);
            let nodes = nodes
                .into_iter()
                .map(|n| {
                    let d = self.constant(default);
                    match n {
                        Some(n) => {
                            let s = self.op(t, OpSpec::NanTo, vec![n, d]);
                            self.label(s, n, &label);
                            Some(s)
                        }
                        None if on_component => Some(d),
                        None => None,
                    }
                })
                .collect();
            return (nodes, Label::new());
        }
        let entries = &self.c.plans.refs[p.index()].entries;
        if entries.is_empty() || matches!(at, At::Missing) {
            return self.targets_of(at, prop, label, t, expected);
        }
        // Past the most values a selection draws, an index is an error
        // (`check_list_indexes`).
        if let (At::Comp(c @ Comp::Elem(..)), Some(prop)) = (&at, prop)
            && prop.sel == PropSel::At(PropAt::List)
            && let Some(k) = entries.first().and_then(|e| e.index.constant_value())
            && let Some(live) = self.component_type(*c).live_len()
        {
            let live = self.slot(*c, live);
            self.g.list_indexes.push((*c, live, k, p));
        }
        // An index a value gives, into a list's entries (#5214).
        let live = match (&at, prop) {
            (At::Comp(c @ Comp::Elem(..)), Some(prop))
                if prop.sel == PropSel::At(PropAt::List)
                    && entries.first().is_some_and(|e| e.index.is_dynamic()) =>
            {
                Some(
                    self.component_type(*c)
                        .live_len()
                        .map(|live| self.slot(*c, live)),
                )
            }
            _ => None,
        };
        // By an iteration's position, into a list whose length a value gives:
        // each iteration its own, any of them.
        let any = entries.first().is_some_and(|e| {
            matches!(e.index.terms[..], [IndexTerm::Iter(_)])
                && prop.is_some_and(|prop| prop.sel == PropSel::At(PropAt::List))
                && self.live_len_of(&at).is_some()
        });
        let (mut nodes, mut label) = self.targets_of(at, prop, label, t, None);
        let written_at = self.c.plans.refs[p.index()].node;
        if self.c.plans.past_written.contains(&written_at)
            && let Some(math) = nodes.first().copied().flatten()
        {
            self.g.past_written.push((math, p));
        }
        let end = self.c.plans.written_ends.get(&written_at).copied();
        let whole = match end {
            Some((_, true)) => nodes.iter().copied().flatten().collect(),
            _ => Vec::new(),
        };
        for (i, entry) in entries.iter().enumerate() {
            self.last_index = None;
            (nodes, label) = match i == 0 && any {
                true => self.entry_at_each(&nodes, entry, label, t),
                false => self.entry_of(&nodes, entry, label, t),
            };
            if i == 0
                && let Some(live) = live
                && let Some((index, n)) = self.last_index.take()
            {
                self.g.value_indexes.push((index, n, live, p));
            }
            if i + 1 == entries.len()
                && let Some((n, _)) = end
                && let Some((index, _)) = self.last_index
            {
                self.g.written_ends.push((index, n, whole.clone(), p));
            }
            self.walking = p;
        }
        (nodes, label)
    }

    /// The element `e` of template `t` sits in: its parent in the
    /// template, else the repeat or choice the template belongs to.
    pub(super) fn enclosing(&self, t: TemplateId, e: ElemId) -> Option<(TemplateId, ElemId)> {
        let template = &self.c.plans.templates[t.index()];
        let scope = template.row(e).name_scope;
        if scope != ROOT_SCOPE && scope != e {
            Some((t, scope))
        } else {
            template.outlined.parent
        }
    }

    /// The display settings the containers around `c` write.
    fn settings_around(&self, c: Comp) -> Option<crate::document::Around<Comp>> {
        let mut at = match c {
            Comp::Elem(t, e) => self.enclosing(t, e),
            Comp::Made(m) => match self.made_owner(m) {
                Some(Comp::Elem(t, e)) => Some((t, e)),
                _ => None,
            },
        };
        let around = std::iter::from_fn(|| {
            let (t, e) = at?;
            at = self.enclosing(t, e);
            let node = self.c.plans.templates[t.index()].row(e).node;
            Some((Comp::Elem(t, e), node))
        });
        self.c.plans.container_settings.of(around)
    }

    /// `up` of element `e` of template `at`, read in template `t` (ADR
    /// 0133): for `hidden`, whether its `hide` or an ancestor's holds; for
    /// `disabled`, its nearest ancestor's flag, else 0. The build reads
    /// the same ports (`Expand::up_slot`).
    fn up_node(&mut self, t: TemplateId, at: TemplateId, e: ElemId, up: Up) -> GraphNode {
        let here = match up {
            Up::Disabled => self.enclosing(at, e),
            _ => Some((at, e)),
        };
        self.up_node_from(t, here, up)
    }

    /// `up` read from element `here` up, `here` included (`up_node`).
    fn up_node_from(
        &mut self,
        t: TemplateId,
        mut here: Option<(TemplateId, ElemId)>,
        up: Up,
    ) -> GraphNode {
        let mut acc: Option<GraphNode> = None;
        while let Some((tx, ex)) = here {
            let ty = self.component_type(Comp::Elem(tx, ex));
            match up {
                Up::Hidden => {
                    if let Some(pi) = ty.prop_index("hide") {
                        let hide = self.slot(Comp::Elem(tx, ex), pi);
                        let holds = self.op(t, OpSpec::Truthy, vec![hide]);
                        acc = Some(match acc {
                            Some(a) => self.op(t, OpSpec::Max, vec![a, holds]),
                            None => holds,
                        });
                    }
                }
                Up::Style(_) | Up::Written => unreachable!("no walk up the tree"),
                Up::Disabled => {
                    if ty.disabled_prop().is_some() {
                        let pi = ty.disabled_prop().expect("a disabled prop");
                        let flag = self.slot(Comp::Elem(tx, ex), pi);
                        return self.op(t, OpSpec::Truthy, vec![flag]);
                    }
                }
            }
            here = self.enclosing(tx, ex);
        }
        acc.unwrap_or_else(|| self.constant(0.0))
    }

    /// Echo row `op` of what `at` stands at: the hidden port holding what
    /// the element writes, else its extend referent's echo, else the
    /// row's default (ADR 0124, 0127). `depth` bounds a chain of extends.
    fn echo_node(&mut self, at: At, from: TemplateId, op: u8, depth: usize) -> GraphNode {
        let c @ Comp::Elem(t, e) = (match at {
            At::Comp(mut c) => {
                // What a collect gathers, as the one it is a copy of.
                while let Some(&of) = self.copy_origin.get(&c) {
                    c = of;
                }
                c
            }
            // Of whichever an index from a value names.
            At::Chosen {
                index,
                label,
                items,
            } if depth < 64 => {
                let each: Vec<GraphNode> = (items.into_iter())
                    .map(|item| {
                        let one = match item {
                            At::Iter(_) => {
                                self.single_component(item).map_or(At::Missing, At::Comp)
                            }
                            item => item,
                        };
                        self.echo_node(one, from, op, depth + 1)
                    })
                    .collect();
                let index = self.or_missing(index);
                return self.choose_over(index, &label, &each, &[], false, from);
            }
            _ => return self.echo_default(op),
        }) else {
            return self.echo_default(op);
        };
        let row = self.c.plans.templates[t.index()].row(e);
        let (node, extend) = (row.node, row.extend);
        if let Some(&port) = self.c.plans.echoes.get(&(node, op)) {
            return self.slot(c, port.index());
        }
        match extend {
            Some(p) if depth < 64 => {
                let walking = self.walking;
                let (referent, _, _) = self.resolve(p, t);
                self.walking = walking;
                // A property is a value of its own, and keeps only the
                // number display settings (PROPERTIES-1.1).
                if self.c.plans.refs[p.index()].prop.is_some()
                    && !crate::components::derived::echoes_a_display_setting(op)
                {
                    return self.echo_default(op);
                }
                // A clone in a copied container holds its original's
                // ports, its echo too, read by its own references (#4419).
                if row.cloned
                    && row.copy.unlinked()
                    && let At::Comp(Comp::Elem(rt, re)) = referent
                    && let Some(port) = self.clone_echo_port(t, e, (rt, re), op)
                {
                    return self.slot(c, port);
                }
                self.echo_node(referent, t, op, depth + 1)
            }
            _ => self.echo_default(op),
        }
    }

    /// The port of echo row `op` that clone `e` of template `t` holds as
    /// its original `(rt, re)` does, planned alike.
    fn clone_echo_port(
        &self,
        t: TemplateId,
        e: ElemId,
        (rt, re): (TemplateId, ElemId),
        op: u8,
    ) -> Option<usize> {
        let plans = &self.c.plans;
        let original = plans.templates[rt.index()].row(re).node;
        let port = plans.echoes.get(&(original, op))?.index();
        let n = |t: TemplateId, e: ElemId| plans.templates[t.index()].plan(e).props.len();
        (port < n(t, e) && n(t, e) == n(rt, re)).then_some(port)
    }

    /// Echo row `op`'s default, a constant.
    fn echo_default(&mut self, op: u8) -> GraphNode {
        match self.c.plans.echo_defaults.get(&op) {
            Some(&v) => self.constant(v),
            None => self.missing(),
        }
    }

    /// Entry `entry.index` of `nodes` taken `entry.width` at a time, read
    /// with `label`: those nodes, none when the index names no entry, or
    /// for a cell index a choose per node over the entries, read plainly.
    fn entry_of(
        &mut self,
        nodes: &[Option<GraphNode>],
        entry: &EntryIndex,
        label: Label,
        t: TemplateId,
    ) -> (Vec<Option<GraphNode>>, Label) {
        if entry.in_handle() {
            return self.entry_in_handle(nodes, entry, label, t);
        }
        let width = usize::from(entry.width);
        let n = nodes.len() / width;
        if entry.index.is_dynamic() {
            // The index cell's own walk, with its own label.
            let (index, index_label) = self.dynamic_index(&entry.index, t);
            let index = self.or_missing(index);
            self.last_index = Some((index, n));
            if self.entry_watch.is_some() {
                let live = self.watched_live.take();
                let within = self.entries_within(live, n, t);
                let here = match within.is_empty() {
                    true => Present::Never,
                    false => {
                        Present::When(self.choose_over(index, &index_label, &within, &[], false, t))
                    }
                };
                self.entry_watch.as_mut().expect("watched").push(here);
            }
            let out = (0..width)
                .map(|j| {
                    if n == 0 {
                        return None;
                    }
                    let column: Vec<GraphNode> = (0..n)
                        .map(|k| nodes[k * width + j])
                        .collect::<Vec<_>>()
                        .into_iter()
                        .map(|node| self.or_missing(node))
                        .collect();
                    Some(self.choose_over(index, &index_label, &column, &label, j == 1, t))
                })
                .collect();
            return (out, Label::new());
        }
        let k = self.index_value(&entry.index, t);
        if self.entry_watch.is_some() {
            let live = self.watched_live.take();
            // By an iteration's position: at each its own, so whether a
            // build finds one follows the repeat's count.
            let by_position = (entry.index.terms.iter()).any(|x| matches!(x, IndexTerm::Iter(_)));
            let here = match (k >= 1 && k as u64 <= n as u64, live) {
                _ if by_position => Present::Always,
                (false, _) => Present::Never,
                (true, None) => Present::Always,
                (true, Some(_)) => {
                    let within = self.entries_within(live, k as usize, t);
                    Present::When(within[k as usize - 1])
                }
            };
            self.entry_watch.as_mut().expect("watched").push(here);
        }
        match (k >= 1 && k as u64 <= n as u64).then(|| (k - 1) as usize) {
            Some(i) => (nodes[i * width..(i + 1) * width].to_vec(), label),
            None => (vec![None; width], label),
        }
    }

    /// The entry of `nodes` at each iteration's position, `entry.index`: a
    /// choose among them by that position.
    fn entry_at_each(
        &mut self,
        nodes: &[Option<GraphNode>],
        entry: &EntryIndex,
        label: Label,
        t: TemplateId,
    ) -> (Vec<Option<GraphNode>>, Label) {
        let width = usize::from(entry.width);
        let &[IndexTerm::Iter(hops)] = &entry.index.terms[..] else {
            return self.entry_of(nodes, entry, label, t);
        };
        if nodes.len() <= width || self.entry_watch.is_some() {
            return self.entry_of(nodes, entry, label, t);
        }
        let mut of = t;
        for _ in 0..hops {
            of = self.g.parent[of.index()].expect("an index's hops stay in the document");
        }
        let position = Known::of(self.position(of) as f64);
        let index = self.value(t, Def::Const(position));
        self.g.scope_leaves.insert(index, ScopeLeaf::IterIndex(of));
        let out = (0..width)
            .map(|j| {
                let column: Vec<GraphNode> = (nodes.iter().skip(j).step_by(width))
                    .map(|&node| self.or_missing(node))
                    .collect();
                Some(self.choose_over(index, &[], &column, &label, j == 1, t))
            })
            .collect();
        (out, Label::new())
    }

    /// Entry `entry.index` inside the value one node holds, as a build
    /// takes it (`entry_in_handle`, ADR 0041): a projection of the
    /// expression it stands for, else the node as a sequence of one.
    fn entry_in_handle(
        &mut self,
        nodes: &[Option<GraphNode>],
        entry: &EntryIndex,
        label: Label,
        t: TemplateId,
    ) -> (Vec<Option<GraphNode>>, Label) {
        let &[Some(node)] = nodes else {
            return (vec![None], label);
        };
        // The words an element writes, held as one text: one of them.
        if self.value_type(node) == PortType::Text {
            let by = crate::program::text_ops::SplitBy::ListItem;
            let s = self.piece_at(node, entry, by, &label, t);
            return (vec![Some(s)], Label::new());
        }
        let cell = if entry.index.is_dynamic() {
            let (index, index_label) = self.dynamic_index(&entry.index, t);
            let index = self.or_missing(index);
            self.last_index = Some((index, usize::MAX));
            Some((index, index_label))
        } else {
            None
        };
        if let Some(expr) = self.math_target(node) {
            return self.entry_of_math(expr, cell, entry, label, t);
        }
        // A number, a text or a boolean an author indexes has no entries.
        if entry.authored() {
            return (vec![None], label);
        }
        match cell {
            Some((index, index_label)) => (
                vec![Some(self.choose_over(
                    index,
                    &index_label,
                    &[node],
                    &label,
                    false,
                    t,
                ))],
                Label::new(),
            ),
            None => match self.index_value(&entry.index, t) {
                1 => (vec![Some(node)], label),
                _ => (vec![None], label),
            },
        }
    }

    /// Entry `entry.index` inside math `expr`: its projection, with the
    /// index `cell` when the index is a cell's.
    fn entry_of_math(
        &mut self,
        expr: GraphNode,
        cell: Option<(GraphNode, Label)>,
        entry: &EntryIndex,
        label: Label,
        t: TemplateId,
    ) -> (Vec<Option<GraphNode>>, Label) {
        let (index, index_label) = match cell {
            Some(c) => c,
            None => {
                let k = self.index_value(&entry.index, t);
                (self.constant(k as f64), Label::new())
            }
        };
        let s = self.op(t, OpSpec::Sym(entry.projection()), vec![expr, index]);
        self.label(s, expr, &label);
        self.label(s, index, &index_label);
        (vec![Some(s)], Label::new())
    }

    /// Entry `entry.index` inside `node`, a derived prop that holds a
    /// math (`entry_in_handle` of a node known to be one).
    fn entry_in_math(
        &mut self,
        node: GraphNode,
        entry: &EntryIndex,
        label: Label,
        t: TemplateId,
    ) -> (Vec<Option<GraphNode>>, Label) {
        let cell = if entry.index.is_dynamic() {
            let (index, index_label) = self.dynamic_index(&entry.index, t);
            Some((self.or_missing(index), index_label))
        } else {
            None
        };
        self.entry_of_math(node, cell, entry, label, t)
    }

    /// Whether `c`, which gives no value here, gives none whatever its
    /// conditions: a conditional with a value in one of its cases does.
    fn never_has_value(&self, c: Comp) -> bool {
        let choice = matches!(c, Comp::Elem(t, e)
            if matches!(self.c.plans.templates[t.index()].row(e).body, Body::Choice(..)));
        !choice || self.children(c).iter().all(|&k| self.holds_no_value(k))
    }

    /// Whether `c`, in a case, is none of a component with a value, a
    /// wrapper of one and a conditional that can show one.
    fn holds_no_value(&self, c: Comp) -> bool {
        let ty = self.component_type(c);
        if ty.stands_for_its_one() {
            return self.children(c).iter().all(|&k| self.holds_no_value(k));
        }
        ty.value_sel().is_none() && self.never_has_value(c)
    }

    /// The type mismatch of the reference being walked, written where one
    /// value is read, which names `c`, a component with none; None where
    /// it is no reference an author wrote there, or what the element
    /// reading it is made from.
    fn no_value_to_read(&self, c: Comp) -> Option<Error> {
        use crate::dast::NodeKind as DastKind;
        let d = self.c.dast;
        let mark = self.c.plans.refs[self.walking.index()].node;
        let reader = self.context;
        let is = |n: NodeId, kind| n != NodeId::NONE && d.kind(n) == kind;
        if !is(mark, DastKind::Macro) || !is(reader, DastKind::Element) {
            return None;
        }
        let made_from =
            |a| crate::dast::is_extend_attr(d.attr_name(a)) && d.attr_children(a).contains(&mark);
        // One in an attribute that takes one value or a condition, on any
        // tag, in a `<when>`, or in a case, which its conditional reads (DIAGNOSTICS-2.8, #3311, #4513).
        let tag = d.str(reader);
        let one_value = matches!(tag, "when" | "conditionalContent")
            || crate::components::values::boolean::reads_one_value(tag)
            || d.attrs(reader).any(|a| {
                d.attr_children(a).contains(&mark)
                    && (crate::dast::same_attr(d.attr_name(a), "condition")
                        || crate::components::attr_unwritten_by_a_mix(tag, d.attr_name(a), true))
            });
        if d.attrs(reader).any(made_from)
            || !one_value
            || !self.never_has_value(c)
            || (std::iter::once(&c).chain(&self.children(c))).any(|&k| {
                let ty = self.component_type(k);
                crate::components::values::boolean::has_a_value_unread(d.str(reader), ty)
            })
        {
            return None;
        }
        let tag = match c {
            Comp::Elem(t, e) => {
                let node = self.c.plans.templates[t.index()].row(e).node;
                is(node, DastKind::Element).then(|| d.str(node))
            }
            _ => None,
        }
        .unwrap_or_else(|| self.component_type(c).tag());
        Some(Error::NoValueToRead {
            mark,
            shown: d.reference_written(mark),
            what: format!("a <{tag}>"),
            reader: format!("a <{}>", d.str(reader)),
        })
    }

    /// The nodes a walk labelled `label` names, by its port or the type's
    /// default, read from template `t`, and the label of a read of them:
    /// the walk's, or none through a cell index, a choose over each item's
    /// whose reads of the items carry it.
    pub(super) fn targets_of(
        &mut self,
        at: At,
        prop: Option<RefProp>,
        label: Label,
        t: TemplateId,
        expected: Option<usize>,
    ) -> (Vec<Option<GraphNode>>, Label) {
        let none = |label| (vec![None; expected.unwrap_or(1)], label);
        let c = match at {
            At::Missing => return none(label),
            At::Chosen {
                index,
                label: index_label,
                items,
            } => {
                let nodes =
                    self.chosen_targets(index, index_label, items, prop, label, t, expected);
                return (nodes, Label::new());
            }
            other => match self.single_component(other) {
                Some(c) => c,
                None => return none(label),
            },
        };
        // A wrapper of one (a group, a pick, a case) read as a value is
        // its component (ACTIONS-1.6, LISTS-2.4).
        let mut c = c;
        while prop.is_none() && self.component_type(c).stands_for_its_one() {
            // A conditional is the case it shows, whichever that is: a
            // stand-in following it, as the build has it (CHOICES-1.8,
            // #3822), never one case read as though always shown.
            if let Some(w) = self.case_stand_in(c) {
                c = w;
                continue;
            }
            match self.shown_children(c)[..] {
                [one] if !self.holds_text_beside(c) => c = one,
                _ => break,
            }
        }
        // A group of one collection read as a value is that collection
        // (`<list><repeat>…</repeat></list>`, #3822).
        // Its children listed only when read as a value: a prop read of a
        // component of many (the document's, by each element) stays linear.
        let shown = if prop.is_none() {
            self.shown_children(c)
        } else {
            Vec::new()
        };
        let c = match shown[..] {
            [one]
                if prop.is_none()
                    && self.component_type(c).value_sel().is_none()
                    && self.component_type(one).default_prop().is_none()
                    && self.component_type(one).value_sel().is_some() =>
            {
                one
            }
            _ => c,
        };
        let ty = self.component_type(c);
        // An error box (an element boxed on a later compile) has no props:
        // what reads one reads the missing value, and what fails about it
        // is reported where it was boxed and by the checks of what names
        // it (an extend of it).
        if ty.plays(Role::Refused) {
            return none(label);
        }
        let sel = match prop {
            // Planned for the type the path was planned to reach; one that
            // reaches another (a repeat's item, typed when its sequence is
            // settled, extended as a `<math>`) finds the prop by name, or
            // has none, rather than reading another type's port.
            Some(p) => p.sel_on(ty),
            // A collection read as a value is the list of its items' values
            // (`ComponentType::value_sel`).
            None => match ty.value_sel() {
                // A collection whose items each hold a math or a number: a
                // repeat's, one component an iteration.
                Some(sel)
                    if ty.default_prop().is_some()
                        || !self.holds_text_beside(c)
                            && (self.shown_children(c).iter().all(|&k| {
                                // A conditional, as the case it shows.
                                let k = self.case_stand_in(k).unwrap_or(k);
                                let kt = self.component_type(k);
                                kt.math_list_ports().is_some()
                                    || kt.value_typed_by_element()
                                    || kt.lists_as_coords()
                            }) && (!matches!(c, Comp::Elem(t, e)
                            if matches!(self.c.plans.templates[t.index()].row(e).body, Body::Repeat { .. }))
                                || self.shown_children(c).len() == 1)) =>
                {
                    Some(sel)
                }
                _ => {
                    let error = self.no_value_to_read(c);
                    // A repeat whose iterations each show a conditional
                    // (`<sum><repeat …><conditionalContent>…` ) that is not
                    // one value whichever case it shows: one with no else,
                    // whose cases show values of different types, or text
                    // read by a reference, not by a math (#3822).
                    let error = error.or_else(|| {
                        let repeat = matches!(c, Comp::Elem(t, e)
                            if matches!(self.c.plans.templates[t.index()].row(e).body, Body::Repeat { .. }));
                        (repeat
                            && self.shown_children(c).iter().any(|&k| {
                                self.component_type(k).def().machinery
                                    == Some(crate::components::Machinery::Choice)
                            }))
                        .then(|| {
                            Error::Unsupported(
                                "a repeat whose iterations hold a <conditionalContent>, read as a list of values, whose cases are not each one value of one type: write each case's value in a <number>, or each in a <math>".into(),
                            )
                        })
                    });
                    let error = error.unwrap_or_else(|| Error::NoDefaultProp(self.comp_label(c)));
                    self.fail(error);
                    return none(label);
                }
            },
        };
        match sel.and_then(|sel| self.sel_slots(c, sel)) {
            Some(nodes) => (nodes, label),
            None => {
                self.fail(Error::UnknownProp {
                    name: self.comp_label(c),
                    tag: ty.tag().into(),
                    prop: match prop {
                        Some(p) => p.name().into_owned(),
                        None => ty.default_prop().unwrap_or_default().into(),
                    },
                });
                none(label)
            }
        }
    }

    /// The nodes a walk through a cell index names: one choose per node
    /// the port has, over the items' nodes, reading the index. The read of
    /// each item carries the walk's label, the read of the index its own;
    /// the reader's read of the choose is then plain.
    #[allow(clippy::too_many_arguments)]
    fn chosen_targets(
        &mut self,
        index: Option<GraphNode>,
        index_label: Label,
        items: Vec<At>,
        prop: Option<RefProp>,
        walk_label: Label,
        t: TemplateId,
        expected: Option<usize>,
    ) -> Vec<Option<GraphNode>> {
        let named: Vec<Comp> = items
            .iter()
            .filter_map(|item| self.component_named(item))
            .collect();
        // Lists read whole, each with a live length: a shorter one is
        // missing past its entries, where its length says it has none.
        let live = named
            .iter()
            .all(|&c| self.component_type(c).lists_live(prop));
        let columns: Vec<Vec<Option<GraphNode>>> = items
            .into_iter()
            .map(|item| {
                self.targets_of(item, prop, walk_label.clone(), t, expected)
                    .0
            })
            .collect();
        let n = columns.iter().map(Vec::len).max().unwrap_or(1);
        // A missing item named `expected` nodes: as many as the rest.
        if !live
            && columns
                .iter()
                .any(|col| col.len() != n && col.iter().any(Option::is_some))
        {
            let error = Error::Unsupported(format!(
                "'${}' names values of different sizes in different items",
                self.display()
            ));
            self.need_live_lists(&named, error);
        }
        let index = self.or_missing(index);
        (0..n)
            .map(|j| {
                // A missing item names as many missing values as the rest.
                let nodes: Vec<GraphNode> = columns
                    .iter()
                    .map(|col| col.get(j).copied().flatten())
                    .collect::<Vec<_>>()
                    .into_iter()
                    .map(|n| self.or_missing(n))
                    .collect();
                let chosen = self.choose_over(index, &index_label, &nodes, &walk_label, false, t);
                // A symbolic math's own cell holds no number: a math that
                // reads the choose reads the expression chosen.
                if let Some(exprs) = self.as_expressions(&nodes, t, &walk_label) {
                    let expr = self.choose_over(index, &index_label, &exprs, &walk_label, false, t);
                    self.chosen_exprs.insert(chosen, expr);
                }
                Some(chosen)
            })
            .collect()
    }

    /// The expression of each of `nodes`, what a cell chooses among, when
    /// one stands for an expression (a symbolic math's `value`) or has a
    /// text as written beside its number (`$v/3`): a number is one. None when none does. As the build's `as_expressions`.
    fn as_expressions(
        &mut self,
        nodes: &[GraphNode],
        t: TemplateId,
        label: &[Coord],
    ) -> Option<Vec<GraphNode>> {
        let exprs: Vec<Option<GraphNode>> = nodes
            .iter()
            .map(|&n| {
                self.expr_target(n)
                    .or_else(|| self.lowered_form(n, t, label))
            })
            .collect();
        if exprs.iter().all(Option::is_none) {
            return None;
        }
        let missing = self.missing();
        let mut out = Vec::with_capacity(nodes.len());
        for (&n, expr) in nodes.iter().zip(exprs) {
            out.push(match expr {
                Some(expr) => expr,
                None if n == missing || self.value_type(n) != PortType::Num => n,
                None => {
                    let ty = self.comp_of(n).map(|(c, _)| self.component_type(c));
                    self.op(
                        t,
                        crate::components::values::math::chosen_as_math(ty),
                        vec![n],
                    )
                }
            });
        }
        Some(out)
    }

    /// A choose in template `t` among `items` by `index`, read with
    /// `index_label`, each item with `item_label`. More items than one
    /// choose reads are read in chunks, a choose over the chunks by the
    /// index's chunk number.
    /// `second` for the second coordinates of points (`VecOp::ChooseY`).
    pub(super) fn choose_over(
        &mut self,
        index: GraphNode,
        index_label: &[Coord],
        items: &[GraphNode],
        item_label: &[Coord],
        second: bool,
        t: TemplateId,
    ) -> GraphNode {
        const CAP: usize = crate::limits::MAX_VEC_IN - 1;
        if items.len() <= CAP {
            let n = byte(items.len());
            let inputs = std::iter::once(index)
                .chain(items.iter().copied())
                .collect();
            let op = match second {
                true => VecOp::ChooseY { n },
                false => VecOp::Choose { n },
            };
            let s = self.op(t, OpSpec::Vec(op), inputs);
            self.label(s, index, index_label);
            for &item in items {
                self.label(s, item, item_label);
            }
            return s;
        }
        let mut chunks = Vec::with_capacity(items.len().div_ceil(CAP));
        for (ci, chunk) in items.chunks(CAP).enumerate() {
            let local = if ci == 0 {
                index
            } else {
                let offset = self.constant((ci * CAP) as f64);
                let s = self.op(t, OpSpec::Sub, vec![index, offset]);
                self.label(s, index, index_label);
                s
            };
            chunks.push(self.choose_over(local, index_label, chunk, item_label, second, t));
        }
        // The chunk the index falls in: floor((index - 1) / CAP) + 1.
        let (one, cap) = (self.constant(1.0), self.constant(CAP as f64));
        let less = self.op(t, OpSpec::Sub, vec![index, one]);
        self.label(less, index, index_label);
        let q = self.op(t, OpSpec::Div, vec![less, cap]);
        let f = self.op(t, OpSpec::Floor, vec![q]);
        let which = self.op(t, OpSpec::Add, vec![f, one]);
        self.choose_over(which, &[], &chunks, &[], second, t)
    }

    /// The coordinate nodes of each item of a list prop plan `p` names
    /// (`$l.points`, `$pg.vertices`), and the label of a read of them.
    pub(super) fn resolve_items(
        &mut self,
        p: RefId,
        t: TemplateId,
    ) -> (Vec<[Option<GraphNode>; 2]>, Label) {
        let (nodes, label) = self.over_items(t, &|this| {
            let (at, prop, label) = this.resolve(p, t);
            if !this.c.plans.refs[p.index()].entries.is_empty() && !matches!(at, At::Missing) {
                this.fail(Error::PathTooDeep(this.display()));
                return (Vec::new(), label);
            }
            (this.items_of(at, prop).into_flattened(), label)
        });
        let items = nodes.chunks_exact(2).map(|xy| [xy[0], xy[1]]).collect();
        (items, label)
    }

    /// The coordinate nodes of each item of the list prop `prop` of what a
    /// walk names.
    fn items_of(&mut self, at: At, prop: Option<RefProp>) -> Vec<[Option<GraphNode>; 2]> {
        if matches!(at, At::Missing) {
            return Vec::new();
        }
        let Some(c) = self.single_component(at) else {
            return Vec::new();
        };
        let component_type = self.component_type(c);
        let Some(prop) = prop else {
            self.fail(Error::PathTooDeep(self.display()));
            return Vec::new();
        };
        let sel = prop.sel_on(component_type);
        if sel == Some(PropSel::At(PropAt::List)) {
            let n = self.n_public(c);
            let shape = self.shape(c);
            return (1..=shape.list_len(n))
                .map(|k| {
                    let at = |j| shape.list_slot(n, k, j).map(|i| self.slot(c, i));

                    [at(0), at(1)]
                })
                .collect();
        }
        // A sequence of points (a curve's control vectors): each entry's
        // two cells in turn.
        if let Some(PropSel::At(PropAt::Sequence(i))) = sel {
            let shape = self.shape(c);
            if shape.sequence_width(i) == 2 {
                let slots: Vec<usize> = shape.sequence_slots(self.n_public(c), i).collect();
                return slots
                    .chunks_exact(2)
                    .map(|xy| [Some(self.slot(c, xy[0])), Some(self.slot(c, xy[1]))])
                    .collect();
            }
        }
        if sel != Some(PropSel::TableList) {
            self.fail(Error::UnknownProp {
                name: self.comp_label(c),
                tag: component_type.tag().into(),
                prop: prop.name().into_owned(),
            });
            return Vec::new();
        }
        component_type
            .table_point_positions()
            .iter()
            .map(|&[x, y]| {
                [
                    Some(self.slot(c, x as usize)),
                    Some(self.slot(c, y as usize)),
                ]
            })
            .collect()
    }
}

/// `count` as [`TemplateGraph::value_indexes`] holds it: how many, at most
/// where a node counts them.
fn counted(count: &Count) -> Option<(usize, Option<GraphNode>)> {
    match *count {
        Count::Fixed(n) => Some((n as usize, None)),
        Count::Node(node) => Some((usize::MAX, Some(node))),
        _ => None,
    }
}

/// Which of `len` stamped entries index `k` (1-based) names, one
/// iteration standing for every iteration, or None for the missing referent: an index past entries
/// that stand for others lands in them.
fn abstract_index(len: usize, k: i64, varies: bool) -> Option<usize> {
    if varies && len > 0 {
        Some((k.max(1) as usize - 1).min(len - 1))
    } else {
        (k >= 1 && k as u64 <= len as u64).then(|| (k - 1) as usize)
    }
}
