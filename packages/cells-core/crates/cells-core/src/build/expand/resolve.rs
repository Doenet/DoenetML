//! Reference resolution at expansion: a [`RefPlan`] followed through scopes,
//! iterations, collects and choice picks to the slots it names.

use super::*;

/// Expand, references: a [`RefPlan`] followed through scopes, iterations,
/// collects and choice picks to the slots it names.
impl<'c> Builder<'c> {
    /// The slot an [`Arg`] names for component `comp` in `scope`.
    pub(in crate::build) fn arg_slot(
        &mut self,
        arg: Arg,
        comp: CompIdx,
        scope: ScopeId,
        component_type: ComponentType,
        pi: usize,
    ) -> Result<SlotId> {
        Ok(match arg {
            Arg::Own(a) => self.slot(comp, a.index()),
            Arg::Const(k) => self.const_slot(k),
            Arg::Elem(el, port) => {
                let other = self.scope_comps[scope.index()][el.index()];
                self.slot(other, port.index())
            }
            Arg::Ref(p, Sel::Whole) => self
                .resolve_one(p, scope)
                .map_err(|e| arity_error_for(e, component_type, pi))?,
            Arg::Ref(p, Sel::Coord(j)) => {
                // A point's coordinates, or a tuple's entries.
                // One math whose tuple is known only as the document runs
                // (a math input, an entry an input chooses): its entry
                // `j + 1` as a number, the blank past its entries (#3444),
                // the math resolved once for every coordinate. A text is
                // the math it writes, parsed in the tick, as a `<point>`
                // reads it (CORE-REQUESTS row 152).
                let (one, targets) = match self.coord_maths.get(&(p, scope)).copied() {
                    Some(expr) => (Some(expr), Vec::new()),
                    None => {
                        let targets = self.resolve_ref(p, scope, Some(2))?;
                        let one = match *targets.as_slice() {
                            [slot] if self.value_type(slot) == ValueType::Text => {
                                Some(self.op_slot(OpSpec::Sym(SymKind::TextAsMath), &[slot], scope))
                            }
                            [slot] => self.math_target(slot),
                            _ => None,
                        };
                        (one, targets)
                    }
                };
                if let Some(expr) = one {
                    self.coord_maths.insert((p, scope), expr);
                    let k = self.const_slot(f64::from(j) + 1.0);
                    let point = component_type.is_made_of_points();
                    let s = self.op_slot(
                        OpSpec::Sym(SymKind::CoordEntry { point }),
                        &[expr, k],
                        scope,
                    );
                    self.typed_slots.push((s, ValueType::Math));
                    // Its number, or the symbol that shows it (`(a, 2)`).
                    return Ok(self.op_slot(OpSpec::Sym(SymKind::Coordinate), &[s], scope));
                }
                // The one coordinate of a point of one dimension (`$Q.xs`,
                // #2989) is its first.
                if let ([one], 0) = (targets.as_slice(), j) {
                    return Ok(*one);
                }
                // A reference naming nothing at the load (an entry of an
                // empty list): each coordinate the blank (#3444).
                let missing = self.missing_slot();
                if targets.is_empty() || targets == [missing] {
                    return Ok(missing);
                }
                // The fourth of a point of three is the blank (#4315), and
                // the third of one of two (an iterate of two, #4287).
                if j >= 2 && targets.len() >= 2 && targets.len() <= j as usize {
                    return Ok(missing);
                }
                if targets.len() < 2 || targets.len() <= j as usize {
                    return Err(Error::ArityMismatch {
                        component_type: component_type.tag().into(),
                        prop: "coords".into(),
                        expected: 2,
                        got: targets.len(),
                    });
                }
                let coord = targets[j as usize];
                // An entry that is math (`(2e, x)`): its number, or the
                // symbol that shows it, never its handle.
                if self.value_type(coord) == ValueType::Math {
                    return Ok(self.op_slot(OpSpec::Sym(SymKind::Coordinate), &[coord], scope));
                }
                coord
            }
            Arg::Ref(p, Sel::Dims) => {
                let targets = self.resolve_ref(p, scope, Some(2))?;
                // One math whose tuple is known only as the document runs:
                // its count, as the template graph has it.
                if let &[slot] = targets.as_slice()
                    && let Some(expr) = self.math_target(slot)
                {
                    return Ok(self.op_slot(OpSpec::Sym(SymKind::CoordCount), &[expr], scope));
                }
                self.const_slot(targets.len() as f64)
            }
            Arg::Ref(p, Sel::Joined) => {
                let targets = self.resolve_ref(p, scope, None)?;
                if targets.is_empty() || targets.len() > usize::from(u8::MAX) {
                    return Err(Error::Unsupported(
                        crate::compile::ir::JOINED_UNCOUNTED.into(),
                    ));
                }
                let join = OpSpec::Sym(SymKind::Join {
                    n: crate::limits::byte(targets.len()),
                    kinds: 0,
                    booleans: false,
                    writes: false,
                });
                self.op_slot(join, &targets, scope)
            }
            Arg::Ref(p, Sel::Item(i, j)) => {
                let items = self.resolve_items(p, scope)?;
                match items.get(i as usize) {
                    Some(item) => item[j as usize],
                    None => self.missing_slot(),
                }
            }
            // A port of the element the path names, whatever prop it is:
            // a copy's port aliasing its referent's (ADR 0032).
            Arg::Ref(p, Sel::Port(k)) => {
                let (target, _) = self.resolve(p, scope)?;
                match target {
                    Resolved::Missing => self.missing_slot(),
                    target => match self.extended_component(target, p, scope)? {
                        Some(c) => self.slot(c, k as usize),
                        None => self.missing_slot(),
                    },
                }
            }
        })
    }

    /// `slot`, which port `pi` of `comp` aliases; or, where the port is the
    /// expression of a copy that may be of one, and `slot` that of a math
    /// that is a number (a collect of both, an item at a time): that number
    /// as an expression, as a stand-in reads one.
    pub(in crate::build) fn as_expr(
        &mut self,
        slot: SlotId,
        comp: CompIdx,
        pi: usize,
        scope: ScopeId,
    ) -> SlotId {
        let of = self.slot_comp[slot.index()];
        let ty = self.components.component_type[comp.index()];
        if of == CompIdx::NONE || ty.prop_index("expr") != Some(pi) || !self.is_symbolic(comp) {
            return slot;
        }
        let ty = self.components.component_type[of.index()];
        if ty.prop_index("expr") != Some(self.slots().port_of(of, slot)) || self.is_symbolic(of) {
            return slot;
        }
        let Some(value) = ty.default_prop().and_then(|dp| ty.prop_index(dp)) else {
            return slot;
        };
        let value = self.slot(of, value);
        let spec = OpSpec::Sym(SymKind::NumberAsMath {
            writes: true,
            symbolic: true,
        });
        self.op_slot(spec, &[value], scope)
    }

    /// Walk a plan from `scope`. Returns where it arrived and the port it
    /// named, if any. An index reads the stamped entries, and one that
    /// reads a cell keeps every entry (`Chosen`).
    pub(in crate::build) fn resolve(
        &mut self,
        plan: RefId,
        scope: ScopeId,
    ) -> Result<(Resolved, Option<RefProp>)> {
        let c = self.compiled.plans;
        let p = &c.refs[plan.index()];
        let mut sc = scope;
        for _ in 0..p.hops {
            sc = self.scopes[sc].0;
        }
        let mut cur = Resolved::Iter(CompIdx::NONE, sc);
        let walk = Walk { plan: p, scope };
        for step in &p.steps {
            cur = self.resolve_step(cur, step, &walk)?;
        }
        Ok((cur, p.prop))
    }

    /// One step of a walk from `cur`. Over a `Chosen`, the step applies to
    /// every item.
    fn resolve_step(&mut self, cur: Resolved, step: &Step, w: &Walk<'c>) -> Result<Resolved> {
        if let Resolved::Chosen { index, items } = cur {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(self.resolve_step(item, step, w)?);
            }
            return Ok(Resolved::Chosen { index, items: out });
        }
        let display = |b: &Self| b.compiled.display_of(w.plan);
        Ok(match step {
            Step::Nothing => Resolved::Missing,
            Step::Elem(e) => {
                let next = match cur {
                    Resolved::Iter(_, s) => Resolved::Comp(self.scope_comps[s.index()][e.index()]),
                    Resolved::Missing => Resolved::Missing,
                    // A name inside a named component: the component's scope.
                    Resolved::Comp(c) => {
                        let s = self.components.scope[c.index()];
                        Resolved::Comp(self.scope_comps[s.index()][e.index()])
                    }
                    Resolved::Chosen { .. } => unreachable!("walked above"),
                };
                // A box, and what is under one and never built, read as
                // undefined: the box's error is the explanation (ADR 0027).
                match next {
                    Resolved::Comp(c)
                        if c == CompIdx::NONE
                            || self.components.component_type[c.index()].plays(Role::Refused) =>
                    {
                        Resolved::Missing
                    }
                    other => other,
                }
            }
            Step::Iface(cid, u) => self.resolve_iface(*cid, u, cur).0,
            // The pick when it is this option's, else nothing (#3894).
            Step::InOption(b) => match cur {
                Resolved::Iter(c, s) => {
                    let inst = &self.choice_insts[self.comp_choice[&c]];
                    let def = &self.compiled.plans.choices[inst.cid.index()];
                    let this = inst
                        .scopes
                        .iter()
                        .position(|&x| x == s)
                        .is_some_and(|j| def.branches[inst.branch_of[j]] == *b);
                    if this { cur } else { Resolved::Missing }
                }
                _ => Resolved::Missing,
            },
            // A name in a gathered item: in its original, the element of
            // that name planning found for the original's element.
            Step::Named(map) => {
                let Resolved::Comp(mut o) = cur else {
                    return Ok(Resolved::Missing);
                };
                while o != CompIdx::NONE && self.comp_instance[o.index()].is_none() {
                    o = self.components.referent(o).unwrap_or(CompIdx::NONE);
                }
                if o == CompIdx::NONE {
                    return Ok(Resolved::Missing);
                }
                let inst = self.instances[self.comp_instance[o.index()].index()];
                let Some(&(_, _, child)) = map
                    .iter()
                    .find(|&&(t, e, _)| t == inst.template && e == inst.elem)
                else {
                    return Ok(Resolved::Missing);
                };
                let s = self.components.scope[o.index()];
                match self.scope_comps[s.index()][child.index()] {
                    c if c == CompIdx::NONE
                        || self.components.component_type[c.index()].plays(Role::Refused) =>
                    {
                        Resolved::Missing
                    }
                    c => Resolved::Comp(c),
                }
            }
            Step::Iter(ip) | Step::Item(_, ip) => {
                let c = match cur {
                    Resolved::Missing => return Ok(Resolved::Missing),
                    // One in error, reached through a pick, holds nothing
                    // to index.
                    Resolved::Comp(c)
                        if self.components.component_type[c.index()].plays(Role::Refused) =>
                    {
                        return Ok(Resolved::Missing);
                    }
                    Resolved::Comp(c) => c,
                    Resolved::Iter(..) => return Err(Error::NotIndexable(display(self))),
                    Resolved::Chosen { .. } => unreachable!("walked above"),
                };
                if self.gathering && matches!(step, Step::Item(..)) && self.pointlists.contains(&c)
                {
                    self.expand_pointlist_once(c)?;
                }
                // A written index of an iteration or of a list's points
                // reads its one entry: collecting all of each of a
                // repeat's iterations made a rebuild quadratic (#3576).
                if !ip.is_dynamic() {
                    let k = self.index_value(ip, w.scope);
                    match step {
                        Step::Iter(_) => {
                            let ri = self.comp_repeat[c.index()];
                            assert!(!ri.is_none(), "planning made an iteration step of a repeat");
                            let scopes = &self.repeats[ri.index()].iter_scopes;
                            return Ok(in_range(scopes.len(), k)
                                .map_or(Resolved::Missing, |j| Resolved::Iter(c, scopes[j])));
                        }
                        Step::Item(Collection::ListPoints, _) => {
                            let (s, n) = (
                                self.components.child_start[c.index()] as usize,
                                self.components.child_count[c.index()] as usize,
                            );
                            return Ok(in_range(n, k).map_or(Resolved::Missing, |j| {
                                self.components.child_list[s + j]
                                    .as_comp()
                                    .map_or(Resolved::Missing, Resolved::Comp)
                            }));
                        }
                        _ => {}
                    }
                }
                // The entries the index reads.
                let entries: Vec<Resolved> = match step {
                    Step::Iter(_) => {
                        let ri = self.comp_repeat[c.index()];
                        assert!(!ri.is_none(), "planning made an iteration step of a repeat");
                        let r = &self.repeats[ri.index()];
                        r.iter_scopes
                            .iter()
                            .map(|&s| Resolved::Iter(c, s))
                            .collect()
                    }
                    Step::Item(Collection::Gathered, _) => {
                        // One gathered from what another gathers, before it.
                        if self.gathering
                            && !self.collected.contains_key(&c)
                            && self.collects.contains(&c)
                        {
                            self.expand_collect_once(c)?;
                            if !self.collected.contains_key(&c) {
                                return Ok(Resolved::Missing);
                            }
                        }
                        let Some(items) = self.collected.get(&c) else {
                            return Err(Error::NotIndexable(display(self)));
                        };
                        items.iter().map(|&i| Resolved::Comp(i)).collect()
                    }
                    // A list of components' items: its children, a copied
                    // list of components among them its items (LISTS-2.5).
                    Step::Item(Collection::Items, _) => {
                        let mut items = Vec::new();
                        self.list_items_of(c, &mut items);
                        items
                    }
                    Step::Item(Collection::ListPoints, _) => {
                        let (s, n) = (
                            self.components.child_start[c.index()] as usize,
                            self.components.child_count[c.index()] as usize,
                        );
                        self.components.child_list[s..s + n]
                            .iter()
                            .map(|e| e.as_comp().map_or(Resolved::Missing, Resolved::Comp))
                            .collect()
                    }
                    Step::Item(Collection::Picks, _) => return Ok(self.resolve_pick(c, ip, w)),
                    Step::Item(..) => unreachable!("planning indexes no other collection"),
                    _ => unreachable!(),
                };
                if ip.is_dynamic() {
                    let index = self.dynamic_index(ip, w.scope)?;
                    return Ok(Resolved::Chosen {
                        index,
                        items: entries,
                    });
                }
                let k = self.index_value(ip, w.scope);
                let item = match in_range(entries.len(), k) {
                    Some(j) => entries[j].clone(),
                    None => Resolved::Missing,
                };
                // An entry of a list whose length is live: nothing while
                // the index passes it (#4378), as the template graph has it.
                let gate = match step {
                    Step::Item(Collection::Items, ip) if ip.constant_value().is_some() => {
                        self.live_gate(c, k, w.scope)
                    }
                    _ => None,
                };
                match gate {
                    Some(index) => Resolved::Chosen {
                        index,
                        items: vec![item, Resolved::Missing],
                    },
                    None => item,
                }
            }
        })
    }

    /// Whether each of the first `n` entries of a list is within its live
    /// length, `live`: a slot that holds 1 while it is.
    fn entries_within(&mut self, live: Option<SlotId>, n: usize, scope: ScopeId) -> Vec<SlotId> {
        let one = self.const_slot(1.0);
        (1..=n)
            .map(|k| match live {
                None => one,
                Some(live) => {
                    let k = self.const_slot(k as f64);
                    let over = self.op_slot(OpSpec::Lt, &[live, k], scope);
                    self.op_slot(OpSpec::Add, &[over, one], scope)
                }
            })
            .collect()
    }

    /// Whether what plan `p`, an indexed reference read from `scope`, names
    /// exists, as the template graph asks it (`Stamp::present`).
    pub(in crate::build) fn present(&mut self, p: RefId, scope: ScopeId) -> Result<Present> {
        let (target, prop) = self.resolve(p, scope)?;
        let mut all = vec![self.present_at(&target, scope)];
        let entries = !self.compiled.plans.refs[p.index()].entries.is_empty();
        if entries && all[0] != Present::Never {
            self.watched_live = match target {
                Resolved::Comp(c) => self.live_slot(c),
                _ => None,
            };
            self.entry_watch = Some(Vec::new());
            let walked = self.value_targets(target, prop, p, None, scope);
            all.extend(self.entry_watch.take().unwrap_or_default());
            self.watched_live = None;
            walked?;
        }
        let mut found = Present::Always;
        for one in all {
            found = match (found, one) {
                (Present::Never, _) | (_, Present::Never) => Present::Never,
                (Present::Always, x) | (x, Present::Always) => x,
                (Present::When(a), Present::When(b)) => {
                    Present::When(self.op_slot(OpSpec::Mul, &[a, b], scope))
                }
            };
        }
        Ok(found)
    }

    /// Whether `target`, where a walk arrived, is anything.
    fn present_at(&mut self, target: &Resolved, scope: ScopeId) -> Present {
        let (index, items) = match target {
            Resolved::Missing => return Present::Never,
            Resolved::Comp(_) | Resolved::Iter(..) => return Present::Always,
            Resolved::Chosen { index, items } => (*index, items),
        };
        if items.is_empty() {
            return Present::Never;
        }
        let slots: Vec<SlotId> = items
            .iter()
            .map(|item| match self.present_at(item, scope) {
                Present::Never => self.missing_slot(),
                Present::Always => self.const_slot(1.0),
                Present::When(s) => s,
            })
            .collect();
        Present::When(self.choose_over(index, &slots, false, scope))
    }

    /// Of `c`, a list with a live length, the choice between its entry `k`
    /// and nothing: 1 while `k` is within the length, else 2.
    fn live_gate(&mut self, c: CompIdx, k: i64, scope: ScopeId) -> Option<SlotId> {
        let live = self.live_slot(c)?;
        let k = self.const_slot(k as f64);
        let over = self.op_slot(OpSpec::Lt, &[live, k], scope);
        let one = self.const_slot(1.0);
        Some(self.op_slot(OpSpec::Add, &[over, one], scope))
    }

    /// The live length of list `c`, where a value gives it.
    fn live_slot(&self, c: CompIdx) -> Option<SlotId> {
        let ty = self.components.component_type[c.index()];
        let pi = ty.live_len()?;
        if pi >= self.slots().n_public(c) {
            return None;
        }
        // Only one whose length a value gives: a fixed one has its entries.
        let i = *self.comp_instance.get(c.index())?;
        if i.is_none() {
            return None;
        }
        let inst = self.instances[i.index()];
        if !self
            .compiled
            .plans
            .live_length_varies(inst.template, inst.elem)
        {
            return None;
        }
        Some(self.slot(c, pi))
    }

    /// `s`, what entry `k` of `c` gives, while `k` is within `c`'s live
    /// length; nothing past it (#4378). `s` itself where `c` has none.
    fn gated(&mut self, c: CompIdx, k: Option<i64>, s: SlotId, scope: ScopeId) -> SlotId {
        let Some(gate) = k.and_then(|k| self.live_gate(c, k, scope)) else {
            return s;
        };
        let missing = self.missing_slot();
        self.choose_over(gate, &[s, missing], false, scope)
    }

    /// The slot holding a dynamic index's value in `scope`: its one cell,
    /// or the sum of its cells and literals (`$s[$i+$j]`, `$s[$i+1]`),
    /// as the template graph sums them (`Walker::dynamic_index`).
    fn dynamic_index(&mut self, ip: &IndexPlan, scope: ScopeId) -> Result<SlotId> {
        let mut index = None;
        let mut k = 0i64;
        for term in &ip.terms {
            match term {
                IndexTerm::Cell(cell, neg) => {
                    let s = self.resolve_one(*cell, scope)?;
                    index = Some(match (index, neg) {
                        (None, false) => s,
                        (None, true) => {
                            let zero = self.const_slot(0.0);
                            self.op_slot(OpSpec::Sub, &[zero, s], scope)
                        }
                        (Some(a), false) => self.op_slot(OpSpec::Add, &[a, s], scope),
                        (Some(a), true) => self.op_slot(OpSpec::Sub, &[a, s], scope),
                    });
                }
                IndexTerm::Const(c) => k += c,
                IndexTerm::Iter(_) | IndexTerm::Holding(_) => {
                    unreachable!("planning refuses an iteration's position beside a cell")
                }
            }
        }
        let mut index = index.expect("a dynamic index reads a cell");
        if k != 0 {
            let c = self.const_slot(k as f64);
            index = self.op_slot(OpSpec::Add, &[index, c], scope);
        }
        Ok(index)
    }

    /// `$s[k]` on select `c`: the pick.
    fn resolve_pick(&self, c: CompIdx, ip: &IndexPlan, w: &Walk<'c>) -> Resolved {
        let inst = &self.choice_insts[self.comp_choice[&c]];
        let k = self.index_value(ip, w.scope);
        match in_range(inst.scopes.len(), k) {
            Some(j) => Resolved::Iter(c, inst.scopes[j]),
            None => Resolved::Missing,
        }
    }

    pub(in crate::build) fn index_value(&self, ip: &IndexPlan, scope: ScopeId) -> i64 {
        let position = |hops: u32| {
            let mut s = scope;
            for _ in 0..hops {
                s = self.scopes[s].0;
            }
            // In a pick of a select, which pick it is.
            match self.pick_ordinal.get(&s) {
                Some(&j) => j as i64,
                None => self.scopes[s].2 as i64,
            }
        };
        let mut total = 0i64;
        for t in &ip.terms {
            total += match t {
                IndexTerm::Const(c) => *c,
                IndexTerm::Iter(hops) => position(*hops),
                IndexTerm::Holding(h) => h.of(position(h.hops)),
                IndexTerm::Cell(..) => unreachable!("a cell index is resolved as `Chosen`"),
            };
        }
        total
    }

    /// The one component an unindexed path or `$r[k]` denotes.
    pub(in crate::build) fn single_component(
        &self,
        target: Resolved,
        plan: RefId,
    ) -> Result<CompIdx> {
        match target {
            Resolved::Comp(c) => Ok(c),
            Resolved::Iter(repeat, s) => {
                let mut comps = self.iteration_components(repeat, s);
                // A setup is no component of a wrapper, nor is what
                // holds nothing (LISTS-2.4).
                comps.retain(|&c| !self.uncounted(c));
                if let [one] = comps[..] {
                    // A pick that is a group of one, beside options of its
                    // component's type, stands for that component (#3668),
                    // as the template graph has it.
                    let mut one = one;
                    if self.comp_choice.contains_key(&repeat) {
                        while self.components.component_type[one.index()].stands_for_its_one()
                            && let [held] = self.shown_child_comps(one)[..]
                        {
                            one = held;
                        }
                    }
                    Ok(one)
                } else {
                    Err(Error::AmbiguousIteration(
                        self.compiled.ref_display(plan),
                        comps.len(),
                    ))
                }
            }
            Resolved::Missing => Err(Error::UnknownName(self.compiled.ref_display(plan))),
            Resolved::Chosen { .. } => Err(Error::UnsupportedFor {
                reason: "changingIndex",
                message: format!(
                    "'${}' names a component by a cell, which only a value can be read through: name a prop of it",
                    self.compiled.ref_display(plan)
                ),
            }),
        }
    }

    /// Slots named by a resolved path, using the default prop when none
    /// was given; through a cell index, a choose over each item's slots,
    /// made in `scope`.
    pub(in crate::build) fn targets_of(
        &mut self,
        target: Resolved,
        prop: Option<RefProp>,
        plan: RefId,
        expected: Option<usize>,
        scope: ScopeId,
    ) -> Result<Vec<SlotId>> {
        let comp = match target {
            Resolved::Missing => {
                let s = self.missing_slot();
                return Ok(vec![s; expected.unwrap_or(1)]);
            }
            Resolved::Chosen { index, items } => {
                return self.chosen_targets(index, items, prop, plan, expected, scope);
            }
            other => self.single_component(other, plan)?,
        };
        // A wrapper of one (a group, a pick, a case) read as a value is
        // its component (ACTIONS-1.6, LISTS-2.4).
        let mut comp = comp;
        while prop.is_none() && self.components.component_type[comp.index()].stands_for_its_one() {
            // A conditional is the case it shows, whichever that is
            // (CHOICES-1.8, #3822), as the template graph has it.
            if let Some(w) = self.case_stand_in(comp) {
                comp = w;
                continue;
            }
            match self.shown_child_comps(comp)[..] {
                [one] => comp = one,
                _ => break,
            }
        }
        // A group of one collection read as a value is that collection
        // (`<list><repeat>…</repeat></list>`, #3822).
        // Its children are read only then: a component of thousands, each
        // naming a prop of it (a matrix input's rows), would list them all
        // for each.
        let may_stand = prop.is_none()
            && self.components.component_type[comp.index()]
                .value_sel()
                .is_none();
        let children = match may_stand {
            true => self.shown_child_comps(comp),
            false => Vec::new(),
        };
        let comp = match children[..] {
            [one]
                if self.components.component_type[one.index()]
                    .default_prop()
                    .is_none()
                    && self.components.component_type[one.index()]
                        .value_sel()
                        .is_some() =>
            {
                one
            }
            _ => comp,
        };
        let component_type = self.components.component_type[comp.index()];
        // An error box has no props: what reads one reads the missing
        // value, as the template graph check takes it (`targets_of` there).
        // The failure is reported where the box was made.
        if component_type.plays(Role::Refused) {
            let s = self.missing_slot();
            return Ok(vec![s; expected.unwrap_or(1)]);
        }
        // The port as the plan resolved it (ADR 0032, decision 5), or the
        // type's default when the plan names none.
        let sel = match prop {
            // A name of one type in one case and of another, its like, in
            // another (an `<integer>` and a `<number>`, CHOICES-1.5) is
            // planned as one of them: on the other, the prop of that name
            // (#4599). One it lacks is refused, never another slot.
            Some(p) => match p.sel_on(component_type) {
                Some(sel) => Some(sel),
                None => {
                    return Err(crate::error::Error::Unsupported(format!(
                        "`.{}` of a name that is a <{}> in one case and a <{}> in another, which has no such property",
                        p.name(),
                        p.of.tag(),
                        component_type.tag()
                    )));
                }
            },
            // A collection read as a value is the list of its items' values
            // (`ComponentType::value_sel`).
            None => match component_type.value_sel() {
                // A collection whose items each hold a math or a number.
                Some(sel)
                    if component_type.default_prop().is_some()
                        || self.shown_child_comps(comp).into_iter().all(|k| {
                            // A conditional, as the case it shows.
                            let k = self.case_stand_in(k).unwrap_or(k);
                            let k = match self.components.referent[k.index()] {
                                r if r != CompIdx::NONE => r,
                                _ => k,
                            };
                            let kt = self.components.component_type[k.index()];
                            kt.math_list_ports().is_some()
                                || kt.value_typed_by_element()
                                || kt.lists_as_coords()
                        }) =>
                {
                    Some(sel)
                }
                _ => return Err(Error::NoDefaultProp(self.slots().comp_label(comp))),
            },
        };
        let slots = sel
            .and_then(|sel| self.sel_slots(comp, sel))
            .ok_or_else(|| Error::UnknownProp {
                name: self.slots().comp_label(comp),
                tag: component_type.tag().into(),
                prop: match prop {
                    Some(p) => p.name().into_owned(),
                    None => component_type.default_prop().unwrap_or_default().into(),
                },
            })?;
        Ok(slots)
    }

    /// The slots a path through a cell index names: one choose per slot
    /// the port has, over the items' slots, reading the index.
    fn chosen_targets(
        &mut self,
        index: SlotId,
        items: Vec<Resolved>,
        prop: Option<RefProp>,
        plan: RefId,
        expected: Option<usize>,
        scope: ScopeId,
    ) -> Result<Vec<SlotId>> {
        // Lists read whole, each with a live length: a shorter one is
        // missing past its entries, as the template graph has it.
        let live = items
            .iter()
            .filter_map(|item| self.component_named(item))
            .all(|c| self.components.component_type[c.index()].lists_live(prop));
        let mut columns = Vec::with_capacity(items.len());
        for item in items {
            columns.push(self.targets_of(item, prop, plan, expected, scope)?);
        }
        // Among no items (a repeat of none yet) as many as are read, as a
        // missing item names.
        let n = columns
            .iter()
            .map(Vec::len)
            .max()
            .unwrap_or(expected.unwrap_or(1));
        let missing = self.missing_slot();
        for col in &mut columns {
            if col.len() != n {
                // A missing item named `expected` slots: as many as the rest.
                if live || col.iter().all(|&s| s == missing) {
                    col.resize(n, missing);
                } else {
                    return Err(Error::Unsupported(format!(
                        "'${}' names values of different sizes in different items",
                        self.compiled.ref_display(plan)
                    )));
                }
            }
        }
        let mut out = Vec::with_capacity(n);
        for j in 0..n {
            let slots: Vec<SlotId> = columns.iter().map(|col| col[j]).collect();
            let chosen = self.choose_over(index, &slots, false, scope);
            // A symbolic math's own cell holds no number: a math that reads
            // the choose reads the expression chosen.
            if let Some(exprs) = self.as_expressions(&slots, scope) {
                let expr = self.choose_over(index, &exprs, false, scope);
                self.chosen_exprs.insert(chosen, expr);
            }
            out.push(chosen);
        }
        Ok(out)
    }

    /// The expression of each of `slots`, what a cell chooses among, when
    /// one stands for an expression (a symbolic math's `value`) or has a
    /// text as written beside its number (`$v/3`): a number is one. None when none does. As the template graph's
    /// `as_expressions`.
    fn as_expressions(&mut self, slots: &[SlotId], scope: ScopeId) -> Option<Vec<SlotId>> {
        let exprs: Vec<Option<SlotId>> = slots
            .iter()
            .map(|&s| self.expr_target(s).or_else(|| self.lowered_form(s, scope)))
            .collect();
        if exprs.iter().all(Option::is_none) {
            return None;
        }
        let missing = self.missing_slot();
        let mut out = Vec::with_capacity(slots.len());
        for (&s, expr) in slots.iter().zip(exprs) {
            out.push(match expr {
                Some(expr) => expr,
                None if s == missing || self.value_type(s) != ValueType::Number => s,
                None => {
                    let ty = match self.slot_comp[s.index()] {
                        CompIdx::NONE => None,
                        c => Some(self.components.component_type[c.index()]),
                    };
                    let math = crate::components::values::math::chosen_as_math(ty);
                    let e = self.op_slot(math, &[s], scope);
                    self.typed_slots.push((e, ValueType::Math));
                    e
                }
            });
        }
        Some(out)
    }

    /// A slot choosing among `items` by the 1-based value of `index`, in
    /// `scope`: NaN past them. More items than one choose reads are read
    /// in chunks, a choose over the chunks by the index's chunk number.
    /// `second` for the second coordinates of points (`VecOp::ChooseY`).
    pub(super) fn choose_over(
        &mut self,
        index: SlotId,
        items: &[SlotId],
        second: bool,
        scope: ScopeId,
    ) -> SlotId {
        const CAP: usize = crate::limits::MAX_VEC_IN - 1;
        if items.len() <= CAP {
            let mut inputs = Vec::with_capacity(items.len() + 1);
            inputs.push(index);
            inputs.extend_from_slice(items);
            let n = byte(items.len());
            let op = match second {
                true => VecOp::ChooseY { n },
                false => VecOp::Choose { n },
            };
            let s = self.op_slot(OpSpec::Vec(op), &inputs, scope);
            // What it holds, as `value_type` reads it, for emit.
            match self.value_type(s) {
                ValueType::Number => {}
                kind => self.typed_slots.push((s, kind)),
            }
            return s;
        }
        let mut chunks = Vec::with_capacity(items.len().div_ceil(CAP));
        for (ci, chunk) in items.chunks(CAP).enumerate() {
            let local = if ci == 0 {
                index
            } else {
                let offset = self.const_slot((ci * CAP) as f64);
                self.op_slot(OpSpec::Sub, &[index, offset], scope)
            };
            chunks.push(self.choose_over(local, chunk, second, scope));
        }
        // The chunk the index falls in: floor((index - 1) / CAP) + 1.
        let one = self.const_slot(1.0);
        let cap = self.const_slot(CAP as f64);
        let less = self.op_slot(OpSpec::Sub, &[index, one], scope);
        let q = self.op_slot(OpSpec::Div, &[less, cap], scope);
        let f = self.op_slot(OpSpec::Floor, &[q], scope);
        let which = self.op_slot(OpSpec::Add, &[f, one], scope);
        self.choose_over(which, &chunks, second, scope)
    }

    /// The slots reference `plan` names from `scope` (`targets_of`).
    pub(in crate::build) fn resolve_ref(
        &mut self,
        plan: RefId,
        scope: ScopeId,
        expected: Option<usize>,
    ) -> Result<Vec<SlotId>> {
        let (target, prop) = self.resolve(plan, scope)?;
        self.port_targets(target, prop, plan, expected, scope)
    }

    /// What a reference to a port names, an answer's response or a list
    /// entry's flag as no request reaches back to it
    /// ([`Plans::read_only`]).
    ///
    /// [`Plans::read_only`]: crate::compile::ir::Plans::read_only
    pub(in crate::build) fn port_targets(
        &mut self,
        target: Resolved,
        prop: Option<RefProp>,
        plan: RefId,
        expected: Option<usize>,
        scope: ScopeId,
    ) -> Result<Vec<SlotId>> {
        let case_of = match target {
            Resolved::Comp(w) if self.compiled.counts_a_case(plan) => {
                Some(self.components.parent[w.index()])
            }
            _ => None,
        };
        let entry = match target {
            Resolved::Comp(c) => self.entry_read_through(plan, c),
            _ => None,
        };
        let mut slots = self.port_targets_of(target, prop, plan, expected, scope)?;
        // A property of an entry: nothing while the entry isn't there.
        if let Some(q) = entry {
            self.while_present(q, &mut slots, scope)?;
        }
        // As the template graph makes it.
        if let Some(cc) = case_of
            && let Some(choice) = self.components.component_type[cc.index()].choice_prop()
        {
            let choice = self.slot(cc, choice);
            let one = self.const_slot(1.0);
            let shown = self.op_slot(OpSpec::Min, &[choice, one], scope);
            for s in &mut slots {
                *s = self.choose_over(shown, &[*s], false, scope);
            }
        }
        if let Some(op) = self.compiled.plans.read_only(plan) {
            for s in &mut slots {
                *s = self.shown(op, *s, scope);
            }
        }
        Ok(slots)
    }

    /// The entry reference `plan` reads a property of, where `c` is the
    /// hidden component made for it ([`Plans::entry_read_through`]).
    ///
    /// [`Plans::entry_read_through`]: crate::compile::ir::Plans::entry_read_through
    fn entry_read_through(&self, plan: RefId, c: CompIdx) -> Option<RefId> {
        if self.compiled.plans.entry_rows.is_empty() {
            return None;
        }
        let i = *self.comp_instance.get(c.index())?;
        if i.is_none() {
            return None;
        }
        let inst = &self.instances[i.index()];
        (self.compiled.plans).entry_read_through(plan, inst.template, inst.elem)
    }

    /// `slots` while what plan `q` names is there; nothing while it isn't
    /// (#4378), as the template graph makes them.
    fn while_present(&mut self, q: RefId, slots: &mut [SlotId], scope: ScopeId) -> Result<()> {
        match self.present(q, scope)? {
            Present::Always => {}
            Present::Never => slots.fill(self.missing_slot()),
            Present::When(there) => {
                for s in slots {
                    *s = self.choose_over(there, &[*s], false, scope);
                }
            }
        }
        Ok(())
    }

    /// What `slot` holds, through `op`, where no request reaches back to
    /// it, and the expression it stands for, if it stands for one.
    fn shown(&mut self, op: OpSpec, slot: SlotId, scope: ScopeId) -> SlotId {
        let expr = self.expr_target(slot).filter(|&e| e != slot);
        let shown = self.op_slot(op, &[slot], scope);
        let kind = self.value_type(slot);
        if kind != ValueType::Number {
            self.derived.insert(shown, kind);
            self.typed_slots.push((shown, kind));
        }
        if let Some(expr) = expr {
            let expr = self.shown(op, expr, scope);
            self.chosen_exprs.insert(shown, expr);
        }
        shown
    }

    /// `targets_of`, then the plan's entry steps on the cells the port
    /// holds (ADR 0041): what a reference to a port names.
    fn port_targets_of(
        &mut self,
        target: Resolved,
        prop: Option<RefProp>,
        plan: RefId,
        expected: Option<usize>,
        scope: ScopeId,
    ) -> Result<Vec<SlotId>> {
        let Some(then) = self.compiled.plans.refs[plan.index()].then else {
            return self.value_targets(target, prop, plan, expected, scope);
        };
        // A generated entry's hide: false (#4378), as the template graph
        // makes it.
        if then.hide {
            let s = self.const_slot(0.0);
            // None past the live end of a list (#4378).
            let k = self.compiled.plans.refs[plan.index()]
                .entries
                .first()
                .and_then(|e| e.index.constant_value());
            if let Resolved::Comp(c) = target {
                return Ok(vec![self.gated(c, k, s, scope)]);
            }
            return Ok(vec![s]);
        }
        // A generated entry's function symbols, the default's.
        if let Some(k) = then.words {
            let text = self.compiled.plans.entry_words[usize::from(k)].expect("kept with the plan");
            let s = self.const_slot(text.index() as f64);
            self.derived.insert(s, ValueType::Text);
            self.typed_slots.push((s, ValueType::Text));
            return Ok(vec![s]);
        }
        // An ordered entry's own hide or hidden: its cell of the list's
        // own-hide or hide sequence (#2982), as the template graph reads it.
        if let Some(which) = then.entry_hide {
            let c = self.single_component(target, plan)?;
            let k = self.compiled.plans.refs[plan.index()]
                .entries
                .first()
                .and_then(|e| e.index.constant_value())
                .and_then(|k| usize::try_from(k).ok());
            let (shape, n) = (self.components.shape(c), self.slots().n_public(c));
            let pi = k.and_then(|k| match which {
                EntryHide::Hidden => shape.row_hide_slot(n, k),
                EntryHide::Own => k
                    .checked_sub(1)
                    .and_then(|i| shape.own_hide_slots(n).nth(i)),
            });
            let Some(pi) = pi else {
                return Ok(vec![self.missing_slot()]);
            };
            let own = self.slot(c, pi);
            // Hidden with what is around the list too (LISTS-2.7).
            if matches!(which, EntryHide::Hidden)
                && let Some(hidden) =
                    RefProp::named(self.components.component_type[c.index()], "hidden")
                && let [list] =
                    self.value_targets(Resolved::Comp(c), Some(hidden), plan, None, scope)?[..]
            {
                let s = self.op_slot(OpSpec::Max, &[own, list], scope);
                return Ok(vec![self.gated(c, k.map(|k| k as i64), s, scope)]);
            }
            return Ok(vec![self.gated(c, k.map(|k| k as i64), own, scope)]);
        }
        // A math's text or LaTeX after its prop (#4417), as the template
        // graph makes it.
        // The coordinates of a point whose count follows a value: the tuple
        // of those it has (#2989), as the template graph makes it.
        let coords = match prop {
            Some(prop) => self.made_coords(&target, prop, plan, scope)?,
            None => None,
        };
        // An entry of a list shows by the list's display settings, as they
        // change (`$l[2].text` with `displayDigits="$dd"`).
        let of_list = match &target {
            Resolved::Comp(c) if !self.compiled.plans.refs[plan.index()].entries.is_empty() => {
                Some(*c)
            }
            _ => None,
        };
        let of_component = match &target {
            Resolved::Comp(c) if !prop.is_some_and(|rp| rp.of.prop_is_integer(&rp.name())) => {
                Some(*c)
            }
            _ => None,
        };
        let slots = match coords {
            Some((kind, inputs)) => {
                let s = self.op_slot(OpSpec::Sym(kind), &inputs, scope);
                self.derived.insert(s, crate::program::ValueType::Math);
                self.typed_slots.push((s, crate::program::ValueType::Math));
                vec![s]
            }
            None => self.value_targets(target, prop, plan, None, scope)?,
        };
        let missing = self.missing_slot();
        // A boolean's text: `true` or `false` (#4378).
        if then.boolean {
            let [one] = slots[..] else {
                return Ok(vec![missing]);
            };
            let spec = OpSpec::Sym(SymKind::Join {
                n: 1,
                kinds: 0,
                booleans: true,
                writes: false,
            });
            let s = self.op_slot(spec, &[one], scope);
            self.derived.insert(s, crate::program::ValueType::Text);
            return Ok(vec![s]);
        }
        let nan = self.const_slot(f64::NAN);
        let (expr, node) = match slots[..] {
            [one] if one != missing => {
                // Its expression where it is a math cell, a blank where the
                // cell holds none (VALUES-1.3), else its number.
                match self.value_type(one) {
                    crate::program::ValueType::Math if then.number => (one, one),
                    crate::program::ValueType::Math => (one, missing),
                    // The expression it stands for, where it has one
                    // (an angle's `radians` of a symbol).
                    _ => (self.expr_target(one).unwrap_or(nan), one),
                }
            }
            // A point's coordinates: the tuple of them.
            [_, _, ..] => {
                let n = crate::limits::byte(slots.len());
                let tuple =
                    self.op_slot(OpSpec::Sym(SymKind::Tuple { n, kinds: 0 }), &slots, scope);
                (tuple, nan)
            }
            _ => return Ok(vec![missing]),
        };
        // Whether an entry is `true` (#5470).
        if then.whether == Some(Whether::True) {
            let s = self.op_slot(OpSpec::Sym(SymKind::IsTrue), &[expr], scope);
            self.derived.insert(s, crate::program::ValueType::Number);
            return Ok(vec![s]);
        }
        // Whether a math or a number is a number (#4176).
        if then.whether == Some(Whether::Number) {
            let spec = OpSpec::Sym(SymKind::MathIs { numeric: false });
            let s = self.op_slot(spec, &[expr, node, nan], scope);
            self.derived.insert(s, crate::program::ValueType::Number);
            // Past the end of a list, no entry to be one (#4378).
            let mut slots = vec![s];
            if of_list.is_some() {
                self.while_present(plan, &mut slots, scope)?;
            }
            return Ok(slots);
        }
        // A math's number, as a math (#3646).
        if then.number {
            let s = self.op_slot(OpSpec::Sym(SymKind::MathNumber), &[expr, node], scope);
            self.derived.insert(s, crate::program::ValueType::Math);
            return Ok(vec![s]);
        }
        // A value of a type that makes its own text or LaTeX of its
        // expression alone: that type's, as the template graph makes it
        // (#5527).
        if of_list.is_none()
            && let Some(op) = prop.and_then(|rp| rp.of.own_text_op(&rp.name(), then.latex))
        {
            let s = self.op_slot(op, &[expr], scope);
            self.derived.insert(s, crate::program::ValueType::Text);
            return Ok(vec![s]);
        }
        // The settings of the list, not an entry of it, or of the component
        // whose property it is (INHERITANCE-1.8), as the template graph
        // reads them.
        let shows_by = of_list.or(of_component);
        let mut inputs = vec![expr, node];
        for name in [
            "displayDigits",
            "displayDecimals",
            "displaySmallAsZero",
            "padZeros",
            "avoidScientificNotation",
            "displayBlanks",
        ] {
            let setting = match shows_by {
                Some(c) => {
                    let ty = self.components.component_type[c.index()];
                    match ty.setting_of(name, prop.map(|rp| rp.sel)) {
                        Some(pi) => (pi < self.slots().n_public(c)).then(|| self.slot(c, pi)),
                        None => match crate::components::derived::display_echo(ty, name) {
                            Some(op) => {
                                let of = Resolved::Comp(c);
                                let echo = self.echo_slot(of, op, plan, scope, 0)?;
                                Some(echo.unwrap_or_else(|| self.echo_default(op)))
                            }
                            None => None,
                        },
                    }
                }
                None => None,
            };
            inputs.push(setting.unwrap_or(nan));
        }
        let spec = OpSpec::Sym(SymKind::MathText {
            latex: then.latex,
            number: false,
            rounded: false,
            plain: false,
        });
        let s = self.op_slot(spec, &inputs, scope);
        self.derived.insert(s, crate::program::ValueType::Text);
        Ok(vec![s])
    }

    /// Echo row `op` of what `target` is: what the element writes, else its
    /// referent's; of whichever an index from a value names, that one's.
    /// None where nothing writes it. `depth` bounds a chain of extends.
    fn echo_slot(
        &mut self,
        target: Resolved,
        op: u8,
        plan: RefId,
        scope: ScopeId,
        depth: usize,
    ) -> Result<Option<SlotId>> {
        let (index, items) = match target {
            _ if depth > 64 => return Ok(None),
            Resolved::Chosen { index, items } => (index, items),
            Resolved::Comp(c) => {
                let node = self.components.dast_node[c.index()];
                if let Some(&port) = self.compiled.plans.echoes.get(&(node, op)) {
                    return Ok(Some(self.slot(c, port.index())));
                }
                match self.stand_in_index.get(&c) {
                    Some(&index) => {
                        let of = self.stand_ins[&c].iter();
                        (index, of.map(|&m| Resolved::Comp(m)).collect())
                    }
                    None => {
                        // A property is a value of its own, and keeps only
                        // the number display settings (PROPERTIES-1.1).
                        if self.extends_a_property(c)
                            && !crate::components::derived::echoes_a_display_setting(op)
                        {
                            return Ok(None);
                        }
                        let next = match self.components.referent[c.index()] {
                            CompIdx::NONE => self.written_extend_referent(c),
                            r => Some(r),
                        };
                        // A clone in a copied container holds its original's
                        // ports, its echo too, read by its own references
                        // (#4419).
                        if let Some(r) = next
                            && let Some(port) = self.clone_echo_port(c, r, op)
                        {
                            return Ok(Some(self.slot(c, port)));
                        }
                        return match next {
                            Some(r) => {
                                self.echo_slot(Resolved::Comp(r), op, plan, scope, depth + 1)
                            }
                            None => Ok(None),
                        };
                    }
                }
            }
            _ => return Ok(None),
        };
        let mut each = Vec::with_capacity(items.len());
        for item in items {
            let item = match item {
                Resolved::Iter(..) => Resolved::Comp(self.single_component(item, plan)?),
                item => item,
            };
            each.push(self.echo_slot(item, op, plan, scope, depth + 1)?);
        }
        if each.iter().all(Option::is_none) {
            return Ok(None);
        }
        let each: Vec<SlotId> = (each.into_iter())
            .map(|s| s.unwrap_or_else(|| self.echo_default(op)))
            .collect();
        Ok(Some(self.choose_over(index, &each, false, scope)))
    }

    /// The port of echo row `op` that `c`, a clone of `r` in a copied
    /// container, holds as `r` does, planned alike.
    fn clone_echo_port(&self, c: CompIdx, r: CompIdx, op: u8) -> Option<usize> {
        let plans = self.compiled.plans;
        let row_of = |x: CompIdx| {
            let i = *self.comp_instance.get(x.index())?;
            if i == InstanceId::NONE {
                return None;
            }
            let inst = self.instances.get(i.index())?;
            let tpl = &plans.templates[inst.template.index()];
            Some((tpl.row(inst.elem), tpl.plan(inst.elem).props.len()))
        };
        let ((row, n), (_, rn)) = (row_of(c)?, row_of(r)?);
        if !row.cloned || !row.copy.unlinked() || n != rn {
            return None;
        }
        let port = plans
            .echoes
            .get(&(self.components.dast_node[r.index()], op))?
            .index();
        (port < n).then_some(port)
    }

    /// Echo row `op`'s default.
    fn echo_default(&mut self, op: u8) -> SlotId {
        let Some(&v) = self.compiled.plans.echo_defaults.get(&op) else {
            return self.missing_slot();
        };
        let slot = self.const_slot(v);
        let held = match crate::components::derived::holds(op) {
            2 => ValueType::Text,
            _ => ValueType::Number,
        };
        self.derived.insert(slot, held);
        if held != ValueType::Number {
            self.typed_slots.push((slot, held));
        }
        slot
    }

    /// `port_targets` before a text or LaTeX after the prop.
    pub(in crate::build) fn value_targets(
        &mut self,
        target: Resolved,
        prop: Option<RefProp>,
        plan: RefId,
        expected: Option<usize>,
        scope: ScopeId,
    ) -> Result<Vec<SlotId>> {
        // An echo (ADR 0124): what the element writes, else its referent's,
        // else the default, read here (ADR 0127).
        if let Some(RefProp { sel, .. }) = prop
            && let Some((op, _)) = sel.derived()
            && crate::components::derived::echo_of(op).is_some()
        {
            let slot = match self.echo_slot(target, op, plan, scope, 0)? {
                Some(slot) => slot,
                None => self.echo_default(op),
            };
            let piece = self.piece_of(op, slot, plan, scope)?;
            return Ok(vec![piece.unwrap_or(slot)]);
        }
        // A style's text prop (ADR 0126, decision 2): what reaches no
        // element has no style to read.
        if let Some(RefProp { sel, .. }) = prop
            && let Some((op, _)) = sel.derived()
            && let Some(crate::components::derived::Up::Style(style)) =
                crate::components::derived::up_of(op)
        {
            let Resolved::Comp(c) = target else {
                return Ok(vec![self.missing_slot()]);
            };
            let slot = self.style_slot(c, style, scope);
            self.derived.insert(slot, ValueType::Text);
            self.typed_slots.push((slot, ValueType::Text));
            return Ok(vec![slot]);
        }
        // The tag a component is written as (PROPERTIES-2.3); what reaches
        // no element is written as none.
        if let Some(RefProp { sel, .. }) = prop
            && let Some((op, _)) = sel.derived()
            && crate::components::derived::up_of(op)
                == Some(crate::components::derived::Up::Written)
        {
            let Resolved::Comp(c) = target else {
                return Ok(vec![self.missing_slot()]);
            };
            let slot = self.written_slot(c, scope);
            self.derived.insert(slot, ValueType::Text);
            self.typed_slots.push((slot, ValueType::Text));
            return Ok(vec![slot]);
        }
        // A derived prop read up the tree: `hidden`, or the `disabled` of
        // a type with no flag (ADR 0133).
        if let Some(RefProp { sel, .. }) = prop
            && let Some((op, _)) = sel.derived()
            && let Some(up) = crate::components::derived::up_of(op)
            && let Resolved::Comp(c) = target
        {
            let slot = self.up_slot(c, up, scope);
            self.derived.insert(slot, ValueType::Number);
            return Ok(vec![slot]);
        }
        // What reaches no element has no ancestors to read: no `disabled`
        // from one.
        if let Some(RefProp { sel, .. }) = prop
            && let Some((op, _)) = sel.derived()
            && crate::components::derived::up_of(op)
                == Some(crate::components::derived::Up::Disabled)
        {
            return Ok(vec![self.const_slot(0.0)]);
        }
        // A derived prop: its operator over the props it reads, made here
        // (ADR 0127).
        if let Some(RefProp { of, sel }) = prop
            && let Some((op, parts)) = sel.derived()
        {
            let mut inputs = Vec::with_capacity(parts.len());
            for &k in parts {
                let part = RefProp::of(of, PropSel::At(PropAt::Position(k as usize)));
                let slots = self.targets_of(target.clone(), Some(part), plan, Some(1), scope)?;
                match slots.first() {
                    Some(&s) => inputs.push(s),
                    None => return Ok(vec![self.missing_slot()]),
                }
            }
            // What the containers around it write (INHERITANCE-1.5, #3214).
            if let Resolved::Comp(c) = target
                && let Some(around) = self.settings_around(c)
            {
                let ty = self.components.component_type[c.index()];
                let read = inputs.clone();
                for (k, setting, other) in
                    crate::components::derived::filled_by_container(op, ty, &around)
                {
                    let mut fill = self.const_slot(around.fixed[setting]);
                    for x in around.live(setting) {
                        if let Some(held) = self.container_echo(x, setting, plan, scope)? {
                            fill = self.op_slot(OpSpec::NanTo, &[held, fill], scope);
                        }
                    }
                    if let Some(other) = other {
                        let [zero, one] = [0.0, 1.0].map(|v| self.const_slot(v));
                        let given = self.op_slot(OpSpec::Mul, &[read[other], zero], scope);
                        let free = self.op_slot(OpSpec::NanTo, &[given, one], scope);
                        let some = self.op_slot(OpSpec::Mul, &[fill, free], scope);
                        fill = self.op_slot(OpSpec::Div, &[some, free], scope);
                    }
                    inputs[k] = self.op_slot(OpSpec::NanTo, &[read[k], fill], scope);
                }
            }
            // A matrix's rows or columns with two indices: the entry of the
            // matrix itself they name.
            let entries = self.compiled.plans.refs[plan.index()].entries.clone();
            if let Some(cols) = crate::components::derived::matrix_line(op)
                && let [a, b] = &entries[..]
            {
                let mut slots = vec![inputs[0]];
                for entry in if cols { [b, a] } else { [a, b] } {
                    slots = self.entry_of(&slots, entry, scope)?;
                }
                return Ok(slots);
            }
            let spec = crate::components::derived::indexed_spec(op, entries.len());
            let spec = match (&target, self.engine.words().filter(|w| w.has_nested())) {
                (&Resolved::Comp(c), Some(w)) => match self.words_place(c, &w) {
                    0 => spec,
                    place => spec.in_language(place),
                },
                _ => spec,
            };
            let slot = self.op_slot(spec, &inputs, scope);
            let held = match crate::components::derived::holds(op) {
                2 => ValueType::Text,
                1 => ValueType::Math,
                _ => ValueType::Number,
            };
            self.derived.insert(slot, held);
            if held != ValueType::Number {
                self.typed_slots.push((slot, held));
            }
            if let Some(piece) = self.piece_of(op, slot, plan, scope)? {
                return Ok(vec![piece]);
            }
            if crate::components::derived::indexed_in_handle(op) {
                let mut slots = vec![slot];
                for entry in &entries {
                    slots = self.entry_of(&slots, entry, scope)?;
                }
                return Ok(slots);
            }
            return Ok(vec![slot]);
        }
        // A number display setting a reference names, read as the type's
        // default where it is not given, as the template graph reads it
        // (`Walker::value_targets`, #2984).
        if let Some(RefProp {
            of,
            sel: PropSel::At(PropAt::Position(i)),
        }) = prop
            && !self.compiled.plans.refs[plan.index()].is_spelled()
            && self.compiled.plans.refs[plan.index()].entries.is_empty()
            && !matches!(target, Resolved::Missing)
            && let Some(default) = crate::components::display_default(of, i)
        {
            let slots = self.targets_of(target, prop, plan, expected, scope)?;
            let d = self.const_slot(default);
            return Ok(slots
                .into_iter()
                .map(|s| self.op_slot(OpSpec::NanTo, &[s, d], scope))
                .collect());
        }
        let entries = &self.compiled.plans.refs[plan.index()].entries;
        if entries.is_empty() || matches!(target, Resolved::Missing) {
            return self.targets_of(target, prop, plan, expected, scope);
        }
        let mut slots = self.targets_of(target, prop, plan, None, scope)?;
        for entry in entries {
            slots = self.entry_of(&slots, entry, scope)?;
        }
        Ok(slots)
    }

    /// The display settings the containers around `c` write.
    fn settings_around(&self, c: CompIdx) -> Option<crate::document::Around<CompIdx>> {
        let up =
            |c: CompIdx| Some(self.components.parent[c.index()]).filter(|p| *p != CompIdx::NONE);
        let around = std::iter::successors(up(c), |&k| up(k));
        (self.compiled.plans.container_settings)
            .of(around.map(|k| (k, self.components.dast_node[k.index()])))
    }

    /// The echo of container `x`, its own or its referent's, that holds
    /// display setting `k`.
    fn container_echo(
        &mut self,
        x: CompIdx,
        k: usize,
        plan: RefId,
        scope: ScopeId,
    ) -> Result<Option<SlotId>> {
        let ty = self.components.component_type[x.index()];
        match crate::components::derived::setting_echo(ty, k) {
            Some(op) => self.echo_slot(Resolved::Comp(x), op, plan, scope, 0),
            None => Ok(None),
        }
    }

    /// The piece `plan`'s one index takes of the text `slot` holds, derived
    /// prop `op` of a text (`$t.words[2]`, #2988) or an element's words
    /// (`$m.functionSymbols[2]`), as the template graph takes it
    /// (`Walker::piece_of`); none where it takes none.
    fn piece_of(
        &mut self,
        op: u8,
        slot: SlotId,
        plan: RefId,
        scope: ScopeId,
    ) -> Result<Option<SlotId>> {
        let Some(by) = crate::components::derived::pieces_split(op) else {
            return Ok(None);
        };
        let [entry] = &self.compiled.plans.refs[plan.index()].entries[..] else {
            return Ok(None);
        };
        let entry = entry.clone();
        self.piece_at(slot, &entry, by, scope).map(Some)
    }

    /// The piece of the text `slot` holds, broken `by`, that `entry`'s
    /// index takes.
    fn piece_at(
        &mut self,
        slot: SlotId,
        entry: &EntryIndex,
        by: crate::program::text_ops::SplitBy,
        scope: ScopeId,
    ) -> Result<SlotId> {
        let index = if entry.index.is_dynamic() {
            self.dynamic_index(&entry.index, scope)?
        } else {
            let k = self.index_value(&entry.index, scope);
            self.const_slot(k as f64)
        };
        let how = self.const_slot(by.code());
        let s = self.op_slot(OpSpec::Sym(SymKind::SplitPiece), &[slot, index, how], scope);
        self.derived.insert(s, ValueType::Text);
        self.typed_slots.push((s, ValueType::Text));
        Ok(s)
    }

    /// Entry `entry.index` of `slots` taken `entry.width` at a time: those
    /// slots, the missing value when the index names no entry, or for a
    /// cell index a choose per slot over the entries.
    fn entry_of(
        &mut self,
        slots: &[SlotId],
        entry: &EntryIndex,
        scope: ScopeId,
    ) -> Result<Vec<SlotId>> {
        if entry.in_handle() {
            return self.entry_in_handle(slots, entry, scope);
        }
        let width = usize::from(entry.width);
        let n = slots.len() / width;
        if entry.index.is_dynamic() {
            let index = self.dynamic_index(&entry.index, scope)?;
            if self.entry_watch.is_some() {
                let live = self.watched_live.take();
                let within = self.entries_within(live, n, scope);
                let here = match within.is_empty() {
                    true => Present::Never,
                    false => Present::When(self.choose_over(index, &within, false, scope)),
                };
                self.entry_watch.as_mut().expect("watched").push(here);
            }
            let mut out = Vec::with_capacity(width);
            for j in 0..width {
                let column: Vec<SlotId> = (0..n).map(|k| slots[k * width + j]).collect();
                out.push(match column[..] {
                    [] => self.missing_slot(),
                    _ => self.choose_over(index, &column, j == 1, scope),
                });
            }
            return Ok(out);
        }
        let k = self.index_value(&entry.index, scope);
        if self.entry_watch.is_some() {
            let live = self.watched_live.take();
            let here = match (in_range(n, k), live) {
                (None, _) => Present::Never,
                (Some(_), None) => Present::Always,
                (Some(i), Some(_)) => {
                    let within = self.entries_within(live, i + 1, scope);
                    Present::When(within[i])
                }
            };
            self.entry_watch.as_mut().expect("watched").push(here);
        }
        Ok(match in_range(n, k) {
            Some(i) => slots[i * width..(i + 1) * width].to_vec(),
            None => vec![self.missing_slot(); width],
        })
    }

    /// Entry `entry.index` inside the value one slot holds (ADR 0041,
    /// decision 2): a projection of the expression it stands for, else
    /// the slot as a sequence of one.
    fn entry_in_handle(
        &mut self,
        slots: &[SlotId],
        entry: &EntryIndex,
        scope: ScopeId,
    ) -> Result<Vec<SlotId>> {
        let &[slot] = slots else {
            return Ok(vec![self.missing_slot()]);
        };
        // The words an element writes, held as one text
        // (`$m.functionSymbols[2]`, #2987): one of them.
        if self.value_type(slot) == ValueType::Text {
            let by = crate::program::text_ops::SplitBy::ListItem;
            return Ok(vec![self.piece_at(slot, entry, by, scope)?]);
        }
        let cell = if entry.index.is_dynamic() {
            Some(self.dynamic_index(&entry.index, scope)?)
        } else {
            None
        };
        if let Some(expr) = self.math_target(slot) {
            let index = match cell {
                Some(c) => c,
                None => {
                    let k = self.index_value(&entry.index, scope);
                    self.const_slot(k as f64)
                }
            };
            let s = self.op_slot(OpSpec::Sym(entry.projection()), &[expr, index], scope);
            self.typed_slots.push((s, ValueType::Math));
            return Ok(vec![s]);
        }
        // A number, a text or a boolean an author indexes has no entries.
        if entry.authored() {
            return Ok(vec![self.missing_slot()]);
        }
        Ok(vec![match cell {
            Some(index) => self.choose_over(index, &[slot], false, scope),
            None => match self.index_value(&entry.index, scope) {
                1 => slot,
                _ => self.missing_slot(),
            },
        }])
    }

    /// Whether `plan` names a copy with a list whose source is missing here,
    /// which holds the missing value.
    fn copies_nothing(&mut self, plan: RefId, scope: ScopeId) -> Result<bool> {
        let (Resolved::Comp(c), None) = self.resolve(plan, scope)? else {
            return Ok(false);
        };
        let copies = |p: &crate::compile::ir::ElemPlan| p.list == ListLen::AsReferent;
        Ok(self.components.referent[c.index()] == CompIdx::NONE
            && self.plan_of(c).is_some_and(copies))
    }

    /// The one slot a reference names, and the label of a reader's edge to
    /// it. Errors with a placeholder `ArityMismatch` (callers fill in type
    /// and prop) when the reference names several cells.
    pub(in crate::build) fn resolve_one(&mut self, plan: RefId, scope: ScopeId) -> Result<SlotId> {
        let slots = self.resolve_ref(plan, scope, Some(1))?;
        match slots[..] {
            [s] => Ok(s),
            // An entry naming nothing at the load (of an empty list): the
            // blank (CORE-REQUESTS row 174).
            [] if !self.compiled.plans.refs[plan.index()].entries.is_empty() => {
                Ok(self.missing_slot())
            }
            // A copy that stands for one value, its source not built yet (in
            // an iteration a build before the last has none of).
            [] if self.copies_nothing(plan, scope)? => Ok(self.missing_slot()),
            _ => Err(Error::ArityMismatch {
                component_type: String::new(),
                prop: String::new(),
                expected: 1,
                got: slots.len(),
            }),
        }
    }
}

/// `arity_error` for prop `pi` of a component type.
pub(in crate::build) fn arity_error_for(
    e: Error,
    component_type: ComponentType,
    pi: usize,
) -> Error {
    let prop = component_type
        .prop_defs()
        .get(pi)
        .map(|d| d.name)
        .unwrap_or("args");
    arity_error(e, component_type, prop)
}

/// Fill in the type and prop of an arity error raised by `resolve_one`.
fn arity_error(e: Error, component_type: ComponentType, prop: &str) -> Error {
    match e {
        Error::ArityMismatch { expected, got, .. } => Error::ArityMismatch {
            component_type: component_type.tag().into(),
            prop: prop.into(),
            expected,
            got,
        },
        other => other,
    }
}

/// What a walk carries from step to step.
struct Walk<'c> {
    plan: &'c RefPlan,
    /// The scope the reference is read from.
    scope: ScopeId,
}

/// Index `k` (1-based) into `len` entries, when it is in range.
pub(in crate::build) fn in_range(len: usize, k: i64) -> Option<usize> {
    (k >= 1 && k as u64 <= len as u64).then(|| (k - 1) as usize)
}

impl Builder<'_> {
    /// `up` of component `c` (ADR 0133), as the template graph reads it
    /// (`up_node`): for `hidden`, whether its `hide` or an ancestor's
    /// holds; for `disabled`, its nearest ancestor's flag, else 0. A
    /// port that holds a constant is read as one, so a port the build
    /// elided (ADR 0123) or a case the build makes is no input.
    fn up_slot(
        &mut self,
        c: CompIdx,
        up: crate::components::derived::Up,
        scope: ScopeId,
    ) -> SlotId {
        use crate::aggregate::AggregateTree;
        use crate::components::derived::Up;
        let parent = |b: &Self, x: CompIdx| {
            Some(b.components.parent[x.index()]).filter(|p| *p != CompIdx::NONE)
        };
        let mut here = Some(c);
        if up == Up::Disabled {
            here = parent(self, c);
        }
        let mut inputs = Vec::new();
        while let Some(x) = here {
            let ty = self.components.component_type[x.index()];
            match up {
                Up::Style(_) | Up::Written => unreachable!("no walk up the tree"),
                Up::Hidden => {
                    if let Some(pi) = ty.prop_index("hide") {
                        match self.const_of(x, pi) {
                            Some(v) if v.is_nan() || v == 0.0 => {}
                            Some(_) => return self.const_slot(1.0),
                            None => inputs.push(self.slot(x, pi)),
                        }
                    }
                }
                Up::Disabled => {
                    if let Some(pi) = ty.disabled_prop() {
                        return match self.const_of(x, pi) {
                            Some(v) => {
                                self.const_slot(f64::from(u8::from(v != 0.0 && !v.is_nan())))
                            }
                            None => {
                                let flag = self.slot(x, pi);
                                self.op_slot(OpSpec::Truthy, &[flag], scope)
                            }
                        };
                    }
                }
            }
            here = parent(self, x);
        }
        let mut acc: Option<SlotId> = None;
        for input in inputs {
            let holds = self.op_slot(OpSpec::Truthy, &[input], scope);
            acc = Some(match acc {
                Some(a) => self.op_slot(OpSpec::Max, &[a, holds], scope),
                None => holds,
            });
        }
        acc.unwrap_or_else(|| self.const_slot(0.0))
    }

    /// The DoenetML component `c` is written as (PROPERTIES-2.3): its own
    /// tag, that of the component it is a clone of where it is one, and the
    /// empty text for one the author didn't write.
    fn written_slot(&mut self, c: CompIdx, scope: ScopeId) -> SlotId {
        let dast = self.compiled.dast;
        let ty = self.components.component_type[c.index()];
        let instance = (self.comp_instance.get(c.index()))
            .filter(|i| **i != InstanceId::NONE)
            .and_then(|i| self.instances.get(i.index()));
        let node = match self.components.dast_node[c.index()] {
            NodeId::NONE => instance
                .and_then(|i| self.compiled.plans.written_as.get(&(i.template, i.elem)))
                .copied(),
            node => Some(node),
        };
        let text = node.map_or_else(String::new, |n| crate::compile::written_doenetml(dast, n));
        let list = self.style_texts.len() as u32;
        self.style_texts
            .push(crate::style::describe::StyleTexts::fixed(ty, text));
        let input = self.const_slot(0.0);
        self.op_slot(
            OpSpec::Sym(crate::program::SymKind::StyleText { list }),
            &[input],
            scope,
        )
    }

    /// `style` of component `c` (ADR 0126, decision 2): a `StyleText`
    /// over its `styleNumber`, and whether it is filled and its sides
    /// where its words tell them, picking among the words of every style
    /// the table of its scope gives, with the style attributes it, or the
    /// nearest of its referents, writes over them. The template graph
    /// reads the same ports (`port_targets` there).
    fn style_slot(
        &mut self,
        c: CompIdx,
        style: crate::style::describe::StyleProp,
        scope: ScopeId,
    ) -> SlotId {
        use crate::aggregate::AggregateTree;
        use crate::style::describe::{StyleTexts, overrides, reads};
        let ty = self.components.component_type[c.index()];
        let (filled, sides) = reads(ty, style);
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
            // A style number planned as a constant is elided where
            // nothing else reads it (ADR 0126, decision 3): its value.
            let input = match pi {
                Some(pi) if name == "styleNumber" => match self.const_of(c, pi) {
                    Some(v) => self.const_slot(v),
                    None => self.slot(c, pi),
                },
                Some(pi) => self.slot(c, pi),
                None => self.const_slot(0.0),
            };
            inputs.push(input);
        }
        // The table of its nearest ancestor that is a scope, else the
        // root's (`Document::style_scope`).
        let tables = self.compiled.plans.styles.clone();
        let mut at = Some(self.components.parent[c.index()]).filter(|p| *p != CompIdx::NONE);
        let mut table = crate::dast::Dast::ROOT;
        while let Some(p) = at {
            let node = self.components.dast_node[p.index()];
            if node != NodeId::NONE && tables.scope(node).is_some() {
                table = node;
                break;
            }
            at = Some(self.components.parent[p.index()]).filter(|q| *q != CompIdx::NONE);
        }
        let dast = self.compiled.dast;
        let over = overrides(|name| {
            let mut k = Some(c);
            for _ in 0..64 {
                let r = k?;
                let node = self.components.dast_node[r.index()];
                let ty = self.components.component_type[r.index()];
                if node != NodeId::NONE
                    && let Some(a) = dast.attr_peek(node, name)
                    && crate::components::accepts_attribute(ty, name)
                {
                    let mut text = String::new();
                    for &ch in dast.attr_children(a) {
                        match dast.kind(ch) {
                            crate::dast::NodeKind::Text => text.push_str(dast.str(ch)),
                            _ => return None,
                        }
                    }
                    return Some(text);
                }
                k = Some(self.components.referent[r.index()]).filter(|x| *x != CompIdx::NONE);
            }
            None
        });
        let list = self.style_texts.len() as u32;
        let localized = self.engine.words().and_then(|w| {
            let place = self.words_place(c, &w);
            w.at(place).describes().then_some(place)
        });
        self.style_texts
            .push(StyleTexts::of(&tables, table, over, style, ty, localized));
        self.op_slot(
            OpSpec::Sym(crate::program::SymKind::StyleText { list }),
            &inputs,
            scope,
        )
    }

    /// Which of the host's `words` are in the language of the document
    /// component `c` is in ([`crate::Words::at`], #5574).
    pub(in crate::build) fn words_place(&self, c: CompIdx, words: &crate::Words) -> u16 {
        if !words.has_nested() {
            return 0;
        }
        let dast = self.compiled.dast;
        let mut at = c;
        loop {
            let up = self.components.parent[at.index()];
            if up == CompIdx::NONE {
                return 0;
            }
            if self.components.component_type[at.index()].plays(Role::Root) {
                // Its own `lang`, else that of what it copies or extends.
                let mut k = at;
                while k != CompIdx::NONE {
                    let node = self.components.dast_node[k.index()];
                    let lang = (node != NodeId::NONE)
                        .then(|| dast.word(node, "lang"))
                        .flatten()
                        .filter(|l| !l.trim().is_empty());
                    if let Some(lang) = lang {
                        return words.place_of(lang);
                    }
                    k = self.components.referent[k.index()];
                }
            }
            at = up;
        }
    }

    /// The items of list of components `c` (LISTS-2.5), in order: its
    /// children, a copied list of components among them its items in
    /// its place (LISTS-2.5).
    fn list_items_of(&self, c: CompIdx, out: &mut Vec<Resolved>) {
        let (s, n) = (
            self.components.child_start[c.index()] as usize,
            self.components.child_count[c.index()] as usize,
        );
        for e in &self.components.child_list[s..s + n] {
            match e.as_comp() {
                Some(x) if self.components.component_type[x.index()].plays(Role::ItemList) => {
                    self.list_items_of(x, out);
                }
                Some(x) => out.push(Resolved::Comp(x)),
                None => out.push(Resolved::Missing),
            }
        }
    }
}
