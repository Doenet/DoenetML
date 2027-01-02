//! Choices at expansion: a select's picks from the document seed, a
//! conditional content's cases, and references through a branch interface.

use super::*;
use crate::compile::ir::num_to_select_port;
use crate::components::SameCell;

/// What says which of its members a stand-in is.
#[derive(Clone, Copy)]
enum ChosenBy {
    /// The case shown; with whether none is, for a list whose length a
    /// value gives, in a conditional with no else.
    Case(SlotId, Option<SlotId>),
    /// An index from a value, and whether it names no member.
    Index(SlotId, SlotId),
}

/// Expand, choices: a select's picks, a conditional content's cases, and
/// references through a branch interface.
impl<'c> Builder<'c> {
    /// Expand choice `cid` at component `comp`; returns its children.
    pub(in crate::build) fn expand_choice(
        &mut self,
        cid: ChoiceId,
        node: NodeId,
        scope: ScopeId,
        comp: CompIdx,
    ) -> Result<Vec<ChildEntry>> {
        let c = self.compiled.plans;
        let def = &c.choices[cid.index()];
        let mut inst = ChoiceInst {
            comp,
            cid,
            scopes: Vec::new(),
            branch_of: Vec::new(),
            iface_comps: Vec::new(),
        };
        let mut kids = Vec::new();
        if !def.reactive {
            // A clone of a select in a copy of a pick takes its original's
            // draws (#3894): the original is built before the copy.
            // A clone of a select in a copy of a pick, and an extend of a
            // select, take the draws of the select they show (#3894, ADR
            // 0140).
            let picks = self.pick(cid, scope)?;
            // A pick's scope is its option and which pick of it this is
            // (ADR 0017), so its state is the option's whatever order the
            // options were drawn in.
            let mut picked: HashMap<usize, u32> = HashMap::default();
            for (j, b) in picks.into_iter().enumerate() {
                let m = picked.entry(b).or_insert(0);
                *m += 1;
                let s = self.scope_for(scope, node, pick_position(b, *m));
                self.pick_ordinal.insert(s, j as u32 + 1);
                if def.follow_pick.is_none() {
                    self.shown_again(def.at, s);
                }
                // What the variant picks in this option (ADR 0085).
                self.assign_option(scope, def.at, j, b, s);
                self.enter_scope(s, def.branches[b]);
                kids.extend(self.expand(def.branches[b], s, comp)?);
                inst.scopes.push(s);
                inst.branch_of.push(b);
            }
        } else {
            let choice = self.components.component_type[comp.index()]
                .choice_prop()
                .expect("a reactive choice has its choice");
            let choice = self.slot(comp, choice);
            for k in 1..=def.branches.len() {
                let s = self.scope_for(scope, node, k as u32);
                let n = Role::Case.ty().prop_defs().len();
                let case =
                    self.new_component(Role::Case.ty(), StrId::NONE, comp, NodeId::NONE, scope, n);
                let pos = self.const_slot(k as f64);
                // The flags that hold it: nothing holds a made case (ADR
                // 0087).
                for h in 0..crate::components::HOLD_PROPS.len() {
                    let Some(at) = Role::Case.ty().hold_prop(h) else {
                        continue;
                    };
                    let flag = self.slot(case, at);
                    self.set_source(flag, BuiltSource::Const(0.0));
                }
                // Nor does it have a style of its own (ADR 0126).
                if let Some(at) = Role::Case.ty().style_prop() {
                    let style = self.slot(case, at);
                    self.set_source(style, BuiltSource::Const(f64::NAN));
                }
                // Its `hide`, which every type has (ADR 0133): not given.
                if let Some(at) = Role::Case.ty().prop_index("hide") {
                    let hide = self.slot(case, at);
                    self.set_source(hide, BuiltSource::Const(f64::NAN));
                }
                let active = Role::Case.ty().gate_prop().expect("a case is a gate");
                let active_slot = self.slot(case, active);
                let source = self.op_source(OpSpec::Eq, &[choice, pos]);
                self.set_source(active_slot, source);
                self.case_scopes.insert(case, s);
                self.shown_again(def.at, s);
                self.enter_scope(s, def.branches[k - 1]);
                let these = self.expand(def.branches[k - 1], s, case)?;
                self.set_children(case, &these);
                for x in these.iter().filter_map(|x| x.as_comp()) {
                    self.components.parent[x.index()] = case;
                }
                kids.push(ChildEntry::comp(case));
                inst.scopes.push(s);
                inst.branch_of.push(k - 1);
            }
            for name in &def.used {
                let component_type = def.iface[name].0;
                // Unnamed: a test path `cc.x` finds the active case's `x`.
                let members = self.members(def, name, &inst);
                let ic = self.stand_in(component_type, &members, comp, scope);
                self.stand_ins.insert(ic, members);
                inst.iface_comps.push(ic);
            }
        }
        if !def.reactive {
            // A name in the picks that is a conditional stands for what that
            // shows, by a stand-in of its own (`picked_now`).
            for name in &def.used {
                self.members(def, name, &inst);
            }
        }
        self.comp_choice.insert(comp, self.choice_insts.len());
        self.choice_insts.push(inst);
        Ok(kids)
    }

    /// The components carrying interface name `name` in every built
    /// branch: the ones its interface component stands for.
    fn members(&mut self, def: &ChoiceDef, name: &str, inst: &ChoiceInst) -> Vec<CompIdx> {
        let elems = &def.iface[name].1;
        let found: Vec<CompIdx> = inst
            .scopes
            .iter()
            .zip(&inst.branch_of)
            .map(|(&s, &b)| self.scope_comps[s.index()][elems[b].index()])
            .filter(|&m| m != CompIdx::NONE)
            .collect();
        found.into_iter().map(|m| self.picked(m)).collect()
    }

    /// What member `m` of a branch interface stands for: itself; for a
    /// `<select>` that picks one whose pick holds one component, that
    /// component; for a `<conditionalContent>` whose every case shows one
    /// component of one type, a stand-in choosing among them by its cases,
    /// missing while none is shown (CHOICES-1.5).
    fn picked(&mut self, m: CompIdx) -> CompIdx {
        let Some(&i) = self.comp_choice.get(&m) else {
            return m;
        };
        if let Some(&w) = self.shown_stand_ins.get(&m) {
            return w;
        }
        let inst = self.choice_insts[i].clone();
        let c = self.compiled.plans;
        let def = &c.choices[inst.cid.index()];
        let one = |b: usize, s: ScopeId| -> Option<CompIdx> {
            let y = c.shown_in_branch(def.branches[b])?;
            Some(self.scope_comps[s.index()][y.index()]).filter(|&c| c != CompIdx::NONE)
        };
        if !def.reactive {
            if def.num_to_select != Some(1) || inst.scopes.len() != 1 {
                return m;
            }
            return match one(inst.branch_of[0], inst.scopes[0]) {
                Some(y) => self.picked(y),
                None => m,
            };
        }
        let Some(shown) = inst
            .scopes
            .iter()
            .zip(&inst.branch_of)
            .map(|(&s, &b)| one(b, s))
            .collect::<Option<Vec<CompIdx>>>()
        else {
            return m;
        };
        let members: Vec<CompIdx> = shown.into_iter().map(|y| self.picked(y)).collect();
        let component_type = self.components.component_type[members[0].index()];
        if members
            .iter()
            .any(|&y| self.components.component_type[y.index()] != component_type)
        {
            return m;
        }
        let scope = self.components.scope[m.index()];
        let w = self.stand_in(component_type, &members, m, scope);
        self.stand_ins.insert(w, members);
        self.choice_insts[i].iface_comps.push(w);
        self.shown_stand_ins.insert(m, w);
        w
    }

    /// What conditional content `m` shows, read as a value: the stand-in
    /// choosing by its cases among the one component each shows, all of
    /// one type, as the template graph's `case_stand_in` makes it
    /// (CHOICES-1.8, #3822). None for anything else.
    pub(in crate::build) fn case_stand_in(&mut self, m: CompIdx) -> Option<CompIdx> {
        let &i = self.comp_choice.get(&m)?;
        let inst = self.choice_insts[i].clone();
        let c = self.compiled.plans;
        let def = &c.choices[inst.cid.index()];
        if !def.reactive
            || def
                .branches
                .iter()
                .any(|&b| self.compiled.text_beside_shown(b))
        {
            return None;
        }
        if let Some(&w) = self.shown_stand_ins.get(&m) {
            return Some(w);
        }
        // A case showing a choice: as the template graph, none.
        let nested = inst.scopes.iter().zip(&inst.branch_of).any(|(&s, &b)| {
            c.shown_in_branch(def.branches[b]).is_some_and(|y| {
                let y = self.scope_comps[s.index()][y.index()];
                y != CompIdx::NONE && self.comp_choice.contains_key(&y)
            })
        });
        if nested {
            return None;
        }
        let w = self.picked(m);
        if w == m {
            return None;
        }
        // Made after the choices' sources: its own now.
        if self.stand_ins_done {
            let choice = self.components.component_type[m.index()]
                .choice_prop()
                .expect("a reactive choice has its choice");
            let choice = self.slot(m, choice);
            let members = self.stand_ins[&w].clone();
            self.stand_in_sources(w, &members, ChosenBy::Case(choice, None));
        }
        Some(w)
    }

    /// The choice of conditional content `m` with no else, 0 while it shows
    /// nothing; None for anything else.
    pub(in crate::build) fn shown_gate(&mut self, m: CompIdx) -> Option<SlotId> {
        let &i = self.comp_choice.get(&m)?;
        let def = &self.compiled.plans.choices[self.choice_insts[i].cid.index()];
        if !def.may_show_none() {
            return None;
        }
        let choice = self.components.component_type[m.index()].choice_prop()?;
        Some(self.slot(m, choice))
    }

    /// What member `m` of a branch interface stands for, as [`Self::picked`]
    /// made it: a one-pick select's pick, followed down, or the stand-in
    /// already made for a conditional; else `m`.
    fn picked_now(&self, mut m: CompIdx) -> CompIdx {
        for _ in 0..64 {
            if let Some(&w) = self.shown_stand_ins.get(&m) {
                return w;
            }
            let Some(&i) = self.comp_choice.get(&m) else {
                return m;
            };
            let inst = &self.choice_insts[i];
            let c = self.compiled.plans;
            let def = &c.choices[inst.cid.index()];
            if def.reactive || def.num_to_select != Some(1) || inst.scopes.len() != 1 {
                return m;
            }
            let s = inst.scopes[0];
            let Some(y) = c.shown_in_branch(def.branches[inst.branch_of[0]]) else {
                return m;
            };
            let next = self.scope_comps[s.index()][y.index()];
            if next == CompIdx::NONE {
                return m;
            }
            m = next;
        }
        m
    }

    /// A component standing for `members`, of their type, with as many
    /// props as the most any of them has: a list as long as the longest,
    /// the shorter ones missing past their end.
    fn stand_in(
        &mut self,
        component_type: ComponentType,
        members: &[CompIdx],
        parent: CompIdx,
        scope: ScopeId,
    ) -> CompIdx {
        // A member copying a list has its referent's entries, known once
        // it is placed: the stand-in takes its slots then
        // (`size_stand_in`, #4584).
        if members.iter().any(|&m| self.unsized_list_copy(m)) {
            let w = self.new_component(component_type, StrId::NONE, parent, NodeId::NONE, scope, 0);
            self.unsized_stand_ins.insert(w, members.to_vec());
            return w;
        }
        let w = self.new_component(component_type, StrId::NONE, parent, NodeId::NONE, scope, 0);
        self.size_as(w, members);
        w
    }

    /// Whether `m` is a copy of a list, or a stand-in for one, whose
    /// entries are not known yet.
    fn unsized_list_copy(&self, m: CompIdx) -> bool {
        if self.unsized_stand_ins.contains_key(&m) {
            return true;
        }
        let ii = self.comp_instance[m.index()];
        if ii.is_none() || self.n_public[m.index()] != NONE {
            return false;
        }
        let inst = self.instances[ii.index()];
        self.compiled.plans.templates[inst.template.index()]
            .plan(inst.elem)
            .list
            == ListLen::AsReferent
    }

    /// Give stand-in `w`, one that waited for its members' entries, its
    /// slots, each member that copies a list placed first. False where a
    /// member still waits for the collects.
    pub(super) fn size_stand_in(
        &mut self,
        w: CompIdx,
        visiting: &mut Vec<CompIdx>,
    ) -> Result<bool> {
        let Some(members) = self.unsized_stand_ins.get(&w).cloned() else {
            return Ok(true);
        };
        if visiting.contains(&w) {
            return Err(Error::Cycle(self.slots().comp_label(w)));
        }
        visiting.push(w);
        let mut placed = true;
        for &m in &members {
            let ii = self.comp_instance[m.index()];
            placed &= if ii.is_none() {
                self.size_stand_in(m, visiting)?
            } else {
                let inst = self.instances[ii.index()];
                self.place_list_copy(inst, visiting)?
            };
        }
        visiting.pop();
        if placed {
            self.unsized_stand_ins.remove(&w);
            self.size_as(w, &members);
        }
        Ok(placed)
    }

    /// Size every stand-in still waiting ([`Self::size_stand_in`]), in the
    /// order they were made.
    pub(super) fn size_stand_ins(&mut self) -> Result<()> {
        let mut waiting: Vec<CompIdx> = self.unsized_stand_ins.keys().copied().collect();
        waiting.order();
        for w in waiting {
            if let Err(e) = self.size_stand_in(w, &mut Vec::new()) {
                self.fail_at_comp(self.components.parent[w.index()]);
                return Err(e);
            }
        }
        Ok(())
    }

    /// The slots of stand-in `w`, as many as the most any of `members`
    /// has, and the entries it decides.
    fn size_as(&mut self, w: CompIdx, members: &[CompIdx]) {
        let component_type = self.components.component_type[w.index()];
        let of: Vec<_> = (members.iter())
            .map(|&m| (self.components.shape(m), self.slots().n_public(m)))
            .collect();
        let n = self.components.shape(w).stand_in_props(&of);
        self.allocate_slots(w, n);
        if n != component_type.prop_defs().len() {
            self.n_public[w.index()] = n as u32;
        }
        if let Some(&first) = members.first()
            && self.components.component_type[first.index()] == component_type
            && let Some(own) = self.components.shape(first).own
        {
            self.components.own_entries.insert(w, own);
        }
    }

    /// The cell of member `m` that prop `pi` of its stand-in `w` reads. A
    /// list's cells sit where its length puts them, which may be another in
    /// each member.
    pub(super) fn member_cell(&self, w: CompIdx, m: CompIdx, pi: usize) -> SameCell {
        let n = |c: CompIdx| self.slots().n_public(c);
        (self.components.shape(w)).cell_in(n(w), pi, self.components.shape(m), n(m))
    }

    /// Sources and kinds of stand-in `w` for `members`: each prop chooses
    /// among theirs by what `by` says; where that may name no member, a
    /// list is then one blank (REFERENCES-1.3, CHOICES-1.5). The members
    /// hold one kind of value per prop, which the stand-in holds too.
    fn stand_in_sources(&mut self, w: CompIdx, members: &[CompIdx], by: ChosenBy) {
        let component_type = self.components.component_type[w.index()];
        let symbolic = members.iter().any(|&m| self.is_symbolic(m));
        let expr = component_type.prop_index("expr");
        let scope = self.components.scope[w.index()];
        let (choice, none) = match by {
            ChosenBy::Case(choice, none) => (choice, none),
            ChosenBy::Index(index, none) => (index, Some(none)),
        };
        // What says how many entries a list has: its length, and what hides
        // each but the first.
        let n_public = self.slots().n_public(w);
        let shape = self.components.shape(w);
        let length = component_type.entry_count_prop();
        let hides: Vec<usize> = shape.hide_slots(n_public).skip(1).collect();
        // Where its rows were dragged, kept by none of them.
        let no_anchors = (component_type.prop_index("rowAnchors"))
            .filter(|_| members.iter().all(|&m| self.keeps_no_anchors(m)));
        for pi in 0..n_public {
            if Some(pi) == no_anchors {
                let (s, missing) = (self.slot(w, pi), self.missing_slot());
                self.set_source(s, BuiltSource::Alias(missing));
                continue;
            }
            let branch_slots: Vec<SlotId> = members
                .iter()
                .map(|&m| {
                    let mt = self.components.component_type[m.index()];
                    let n_m = self.slots().n_public(m);
                    // A symbolic stand-in's expression, from a member whose
                    // value is a number (a lowered math, or a number): that
                    // number as an expression, as the template graph has it,
                    // or its text as written (`$v + 1`, #3471).
                    if symbolic && Some(pi) == expr && !self.is_symbolic(m) {
                        return match mt
                            .default_prop()
                            .and_then(|dp| mt.prop_index(dp))
                            .filter(|&q| q < n_m)
                        {
                            Some(q) => {
                                let value = self.slot(m, q);
                                if let Some(form) = self.lowered_form(value, scope) {
                                    return form;
                                }
                                self.op_slot(
                                    crate::components::values::math::chosen_as_math(Some(mt)),
                                    &[value],
                                    scope,
                                )
                            }
                            None => self.missing_slot(),
                        };
                    }
                    match self.member_cell(w, m, pi) {
                        SameCell::At(q) => self.slot(m, q),
                        SameCell::PastHidden => self.const_slot(1.0),
                        SameCell::Is(v) => self.const_slot(v as f64),
                        SameCell::Past => self.missing_slot(),
                    }
                })
                .collect();
            // One kind of value in every branch: checked when compiled
            // (ADR 0032, `compile/stages/seal/types.rs`), but for a
            // branch whose member has no such prop, the missing value,
            // which is a text, or a math, where the others are.
            let holds = |k: ValueType| branch_slots.iter().any(|&b| self.value_type(b) == k);
            let kind = if holds(ValueType::Text) {
                ValueType::Text
            } else if holds(ValueType::Math) {
                ValueType::Math
            } else {
                self.value_type(branch_slots[0])
            };
            let s = self.slot(w, pi);
            // By an index from a value: in chunks where it chooses among
            // more than one choose reads, and what it names nothing by.
            let counts = length == Some(pi) || hides.contains(&pi);
            let source = if let Some(none) = none
                && (counts || matches!(by, ChosenBy::Index(..)))
            {
                let chosen = self.choose_over(choice, &branch_slots, false, scope);
                BuiltSource::Alias(if length == Some(pi) {
                    let one = self.const_slot(1.0);
                    let which = self.op_slot(OpSpec::Add, &[none, one], scope);
                    self.choose_over(which, &[chosen, one], false, scope)
                } else if counts {
                    let hidden = self.op_slot(OpSpec::Truthy, &[chosen], scope);
                    self.op_slot(OpSpec::Max, &[hidden, none], scope)
                } else {
                    chosen
                })
            } else {
                let n = byte(branch_slots.len());
                let inputs: Vec<SlotId> = std::iter::once(choice).chain(branch_slots).collect();
                self.op_source(OpSpec::Vec(VecOp::Choose { n }), &inputs)
            };
            self.set_source(s, source);
            // A text, and a math the members hold as an expression (a math
            // list's entries): the stand-in holds the same kind, else its
            // value is read as a number (CORE-REQUESTS row 32's "0, 1").
            if matches!(kind, ValueType::Text | ValueType::Math) {
                self.typed_slots.push((s, kind));
            }
        }
        if symbolic && let Some(pi) = component_type.prop_index("expr") {
            let s = self.slot(w, pi);
            self.typed_slots.push((s, ValueType::Math));
        }
    }

    /// A select's picks: option indices drawn from a stream that depends on
    /// the document seed and the select's position (its element and the
    /// iteration chain it sits in), so it draws the same way in every build.
    fn pick(&mut self, cid: ChoiceId, scope: ScopeId) -> Result<Vec<usize>> {
        let own = &self.compiled.plans.choices[cid.index()];
        // Pick k of another: the option that is (#3894).
        if let (Some(p), Some(k)) = (own.follows, own.follow_pick) {
            let Some((s, t, e)) = self.site_of(p, scope, own.at.0)? else {
                return Ok(Vec::new());
            };
            let Body::Choice(source) = self.compiled.plans.templates[t.index()].row(e).body else {
                return Ok(Vec::new());
            };
            let picks = self.pick(source, s)?;
            return Ok(picks.get(k as usize - 1).copied().into_iter().collect());
        }
        // The select it is drawn as: itself, or the one it shows.
        let (scope, t, e) = self.draw_site(scope, own.at.0, own.at.1)?;
        // One in error picks nothing: its error is the explanation.
        let Body::Choice(cid) = self.compiled.plans.templates[t.index()].row(e).body else {
            return Ok(Vec::new());
        };
        let def = &self.compiled.plans.choices[cid.index()];
        let n = def.branches.len();
        // A select with no options picks nothing.
        if n == 0 {
            return Ok(Vec::new());
        }
        if def.follow_pick.is_some() {
            return self.pick(cid, scope);
        }
        // What the document's variant picks (ADR 0085), or the variant of
        // the section it sits in.
        self.settle_sections(scope, t, e);
        if let Some(indices) = self.desired_indices(scope, t, e)
            && indices.iter().all(|&i| i >= 1 && i as usize <= n)
        {
            return Ok(indices.iter().map(|&i| i as usize - 1).collect());
        }
        let mut h = self.seeded_stream(scope, t, e);
        // The number the check evaluated (ADR 0037), or its value in this
        // scope as the build before this one had it (ADR 0129).
        let num_to_select = match self.compiled.plans.num_to_select(cid) {
            PickCount {
                varies: true, most, ..
            } => self.live_picks(scope, t, e).min(most),
            PickCount { most, .. } => most,
        };
        if num_to_select as usize > crate::limits::MAX_PICKS {
            return Err(crate::limits::too_many_picks(f64::from(num_to_select)));
        }
        // The options picked for the variant it is in (ADR 0085), in an
        // order drawn when it picks more than one.
        if !def.for_variants.is_empty()
            && let Some(name) = self.variant_name(scope, t, e)
        {
            // One that names it twice is picked twice (#3902).
            let mut options: Vec<usize> = (0..n)
                .flat_map(|b| def.for_variants[b].iter().map(move |v| (b, v)))
                .filter(|&(_, v)| *v == name)
                .map(|(b, _)| b)
                .collect();
            if !options.is_empty() {
                if num_to_select > 1 {
                    for i in (1..options.len()).rev() {
                        h = splitmix(h);
                        let u = (h >> 11) as f64 / (1u64 << 53) as f64;
                        let j = ((u * (i + 1) as f64) as usize).min(i);
                        options.swap(i, j);
                    }
                }
                return Ok(options);
            }
        }
        // Another selection's pick, in the nearest scope of its template
        // around this one, says whether an option may come twice.
        let mut with_replacement = def.with_replacement;
        if let Some((at, says)) = &def.replacement_by {
            let (mut s, mut u) = (scope, t);
            while u != at.0 {
                s = self.scopes[s].0;
                u = (self.compiled.plans.templates[u.index()].parent)
                    .ok_or_else(Self::draws_unknown)?
                    .0;
            }
            let Body::Choice(by) = self.compiled.plans.templates[u.index()].row(at.1).body else {
                return Ok(Vec::new());
            };
            let picked = self.pick(by, s)?;
            with_replacement = (picked.first())
                .and_then(|&b| says.get(b).copied())
                .unwrap_or(false);
        }
        let mut weights = def.weights.clone();
        if weights.iter().any(|w| w.is_nan()) {
            let at: Vec<(usize, NodeId)> = (def.weights_at.iter())
                .map(|&(option, by, _)| (option, by))
                .collect();
            for (i, (option, by)) in at.into_iter().enumerate() {
                if weights[option].is_nan() {
                    weights[option] = self.live_weight(scope, t, e, (i, by));
                }
            }
        }
        let mut picks = Vec::with_capacity(num_to_select as usize);
        for _ in 0..num_to_select {
            h = splitmix(h);
            let total: f64 = weights.iter().sum();
            let mut r = (h >> 11) as f64 / (1u64 << 53) as f64 * total;
            let mut b = n - 1;
            for (i, &w) in weights.iter().enumerate() {
                if r < w {
                    b = i;
                    break;
                }
                r -= w;
            }
            picks.push(b);
            if !with_replacement {
                weights[b] = 0.0;
            }
        }
        Ok(picks)
    }

    /// How many options the select at `(scope, t, e)` picks, whose
    /// `numToSelect` a value gives: as many as the build before found, none
    /// in the first; kept in `lengths`, so another build follows one that
    /// picked too few.
    fn live_picks(&mut self, scope: ScopeId, t: TemplateId, e: ElemId) -> u32 {
        let key = (scope, self.repeat_node(t, e));
        let gathered = self.counts.get(key.0, key.1);
        let list = self.scope_comps[scope.index()][e.index()];
        if list != CompIdx::NONE
            && !self.lengths.iter().any(|l| l.key == key)
            && let Some(prop) = self.components.component_type[list.index()].prop_index("numItems")
        {
            self.lengths.push(Length {
                list,
                prop,
                key,
                gathered,
            });
        }
        gathered
    }

    /// The weight of the option `by` writes, the `i`th written with a
    /// reference, of the select at `(scope, t, e)`, where its scope or the
    /// document's variant decides it: what the build before found, 0 in the
    /// first; kept in `weights`, so another build follows one that drew by
    /// another (#5805).
    fn live_weight(
        &mut self,
        scope: ScopeId,
        t: TemplateId,
        e: ElemId,
        (i, by): (usize, NodeId),
    ) -> f64 {
        let key = (scope, by);
        let drawn = self.counts.get(key.0, key.1);
        let select = self.scope_comps[scope.index()][e.index()];
        if select != CompIdx::NONE && !self.weights.iter().any(|w| w.1 == key) {
            let port = num_to_select_port(
                self.compiled.plans.templates[t.index()]
                    .row(e)
                    .component_type,
            ) + 1
                + i;
            let slot = self.slot(select, port);
            self.weights.push((slot, key, drawn));
        }
        f64::from(f32::from_bits(drawn))
    }

    /// Sources of the interface components of reactive choices: each
    /// public prop chooses among the branches' cells by the choice cell.
    /// Must run before instance sources.
    pub(in crate::build) fn choice_sources(&mut self) {
        for i in 0..self.choice_insts.len() {
            let inst = self.choice_insts[i].clone();
            // A load-time choice has no interface stand-ins.
            let Some(choice) = self.components.component_type[inst.comp.index()].choice_prop()
            else {
                continue;
            };
            let choice = self.slot(inst.comp, choice);
            let no_else = self.compiled.plans.choices[inst.cid.index()].may_show_none();
            let scope = self.components.scope[inst.comp.index()];
            for &ic in &inst.iface_comps {
                let members = self.stand_ins[&ic].clone();
                let counted = self.components.component_type[ic.index()].entry_count_prop();
                // The list made of the whole of what a case holds is one of
                // no items then (CHOICES-1.8).
                let whole = members.iter().any(|&m| {
                    let node = self.components.dast_node[m.index()];
                    self.compiled.dast.is_whole_case_list(node)
                });
                let none = counted.filter(|_| no_else && !whole).map(|_| {
                    let zero = self.const_slot(0.0);
                    self.op_slot(OpSpec::Eq, &[choice, zero], scope)
                });
                self.stand_in_sources(ic, &members, ChosenBy::Case(choice, none));
            }
        }
        self.stand_ins_done = true;
        self.index_stand_in_sources();
    }

    /// Sources of the stand-ins made since the last call for whichever item
    /// an index from a value names.
    fn index_stand_in_sources(&mut self) {
        for (w, index) in std::mem::take(&mut self.index_stand_ins) {
            let members = self.stand_ins[&w].clone();
            let scope = self.components.scope[w.index()];
            let ones = vec![self.const_slot(1.0); members.len()];
            let one = self.choose_over(index, &ones, false, scope);
            let some = self.op_slot(OpSpec::IsFinite, &[one], scope);
            let none = self.op_slot(OpSpec::Not, &[some], scope);
            self.stand_in_sources(w, &members, ChosenBy::Index(index, none));
        }
    }

    /// A stand-in of type `ty` for `m`, which the `extend` planned as `p`
    /// names from `scope`, of a type that is a `ty`.
    pub(super) fn shown_as(
        &mut self,
        m: CompIdx,
        ty: ComponentType,
        p: RefId,
        scope: ScopeId,
    ) -> CompIdx {
        if let Some(&Some(w)) = self.extend_stand_ins.get(&(p, scope)) {
            return w;
        }
        let w = self.stand_in(ty, &[m], self.components.parent[m.index()], scope);
        self.stand_ins.insert(w, vec![m]);
        self.extend_stand_ins.insert((p, scope), Some(w));
        let first = self.const_slot(1.0);
        self.index_stand_ins.push((w, first));
        if self.stand_ins_done {
            self.index_stand_in_sources();
        }
        w
    }

    /// The component `target`, which the `extend` planned as `p` names from
    /// `scope`, is; by an index from a value, a stand-in for whichever item
    /// it is, one for all that read it. None where it names nothing.
    pub(super) fn extended_component(
        &mut self,
        target: Resolved,
        p: RefId,
        scope: ScopeId,
    ) -> Result<Option<CompIdx>> {
        let (index, items) = match target {
            Resolved::Missing => return Ok(None),
            Resolved::Chosen { index, items } => (index, items),
            target => return self.single_component(target, p).map(Some),
        };
        if let Some(&w) = self.extend_stand_ins.get(&(p, scope)) {
            return Ok(w);
        }
        // What a renderer reads through it goes by one index alone.
        let target = match self.index_cells(p, scope) {
            Some(_) => {
                let own = self.compiled.plans.extended_as(p);
                self.chosen_component(index, items, p, self.root, scope, own)?
            }
            None => Resolved::Chosen { index, items },
        };
        let w = match target {
            Resolved::Missing => None,
            target => Some(self.single_component(target, p)?),
        };
        self.extend_stand_ins.insert((p, scope), w);
        if self.stand_ins_done {
            self.index_stand_in_sources();
        }
        Ok(w)
    }

    /// The stand-in for whichever of `items` the cell `index` names, whole
    /// (`$r[$i]`, REFERENCES-1.3), made for `parent`; nothing among none.
    /// Refused where they are not each one component of one type whose
    /// props are all it shows. Lists of one length are of the type `own`
    /// where they are it (a `<sort>` a copied section holds).
    pub(super) fn chosen_component(
        &mut self,
        index: SlotId,
        items: Vec<Resolved>,
        plan: RefId,
        parent: CompIdx,
        scope: ScopeId,
        own: Option<ComponentType>,
    ) -> Result<Resolved> {
        let mut members = Vec::with_capacity(items.len());
        // Where each item stands among the members: nowhere for one that is
        // missing, an iteration's own repeat not having made it, or not yet
        // (`$r[$i][2]`), which is a blank when chosen.
        let mut places = Vec::with_capacity(items.len());
        for item in &items {
            match item {
                Resolved::Missing => places.push(f64::NAN),
                Resolved::Chosen { .. } => return Ok(Resolved::Chosen { index, items }),
                item => {
                    members.push(self.single_component(item.clone(), plan)?);
                    places.push(members.len() as f64);
                }
            }
        }
        let Some(&first) = members.first() else {
            return Ok(Resolved::Missing);
        };
        let ty = self.components.component_type[first.index()];
        // An `extend`'s holds what it shows itself.
        if parent != self.root && !crate::components::types::chosen_by_index(ty)
            || members
                .iter()
                .any(|&m| self.components.component_type[m.index()] != ty)
        {
            return Ok(Resolved::Chosen { index, items });
        }
        if members.iter().any(|&m| self.unsized_list_copy(m)) {
            return Ok(Resolved::Chosen { index, items });
        }
        let lens: Vec<usize> = members
            .iter()
            .map(|&m| self.components.shape(m).list_len(self.slots().n_public(m)))
            .collect();
        let shape = self.components.shape(first);
        let same = members.iter().all(|&m| self.components.shape(m) == shape);
        let one_len = same && lens.iter().all(|&n| n == lens[0]);
        let any = shape.any_length().filter(|_| same);
        let w = match any.filter(|_| !(one_len && own == Some(ty))) {
            // A list, as long as whichever it is.
            Some(ty) => {
                let w = self.new_component(ty, StrId::NONE, parent, NodeId::NONE, scope, 0);
                let longest = lens.iter().copied().max().unwrap_or(0);
                let n = ty.prop_defs().len() + ty.list_props(longest);
                self.allocate_slots(w, n);
                self.n_public[w.index()] = n as u32;
                w
            }
            None if one_len => self.stand_in(ty, &members, parent, scope),
            None => return Ok(Resolved::Chosen { index, items }),
        };
        let index = if members.len() < places.len() {
            let places: Vec<SlotId> = places.into_iter().map(|k| self.const_slot(k)).collect();
            self.choose_over(index, &places, false, scope)
        } else {
            index
        };
        self.stand_ins.insert(w, members);
        self.index_stand_ins.push((w, index));
        self.stand_in_index.insert(w, index);
        if let Some((base, cells, of)) = self.chosen_among(plan, &items, scope) {
            self.chosen_slots.push((w, base, cells, of));
        }
        Ok(Resolved::Comp(w))
    }

    /// Where the interface name with name-table id `id` of choice `cid`
    /// lands from `cur`. From the missing value (a choice that is a box,
    /// read as undefined, ADR 0027) it is the missing value: a boxed
    /// choice has no interface to look the name up in, and one has none for
    /// a name only what is boxed reads.
    pub(in crate::build) fn resolve_iface(
        &self,
        cid: ChoiceId,
        id: &[NameId],
        cur: Resolved,
    ) -> (Resolved, ScopeId) {
        let def = &self.compiled.plans.choices[cid.index()];
        let Some(&u) = def.used_at.get(id) else {
            return (Resolved::Missing, ScopeId::DOCUMENT);
        };
        // What an element in error holds is not made.
        let made = |c: CompIdx| {
            if c == CompIdx::NONE {
                Resolved::Missing
            } else {
                Resolved::Comp(c)
            }
        };
        match cur {
            Resolved::Iter(c, s) => {
                let elems = &def.iface[&def.used[u.index()]].1;
                let inst = &self.choice_insts[self.comp_choice[&c]];
                let j = inst
                    .scopes
                    .iter()
                    .position(|&x| x == s)
                    .expect("a pick of this select");
                let s = inst.scopes[j];
                // What the name stands for in that pick, as the interface's
                // stand-in has it (`picked`): a one-pick select is what it
                // picked (CORE-REQUESTS row 71).
                let m = self.scope_comps[s.index()][(elems[inst.branch_of[j]]).index()];
                (made(self.picked_now(m)), s)
            }
            Resolved::Comp(c) => {
                let inst = &self.choice_insts[self.comp_choice[&c]];
                (
                    made(inst.iface_comps[u.index()]),
                    self.components.scope[c.index()],
                )
            }
            Resolved::Missing => (Resolved::Missing, ScopeId::DOCUMENT),
            Resolved::Chosen { .. } => unreachable!("a walk steps into each chosen item"),
        }
    }
}

/// Expand, a load-time choice's seed: the stream a select draws from, stable
/// across builds and versions.
impl<'c> Builder<'c> {
    /// Where the element at `(scope, t, e)` draws: there, unless it is
    /// shown again (an extend of a select, or what is in a pick, a case or
    /// an iteration of one shown again, ADR 0140), when it draws as what it
    /// shows does. The bodies are outlined from the same DoenetML, so what
    /// is in one has a counterpart of the same node in the other.
    pub(super) fn draw_site(
        &mut self,
        mut scope: ScopeId,
        mut t: TemplateId,
        mut e: ElemId,
    ) -> Result<(ScopeId, TemplateId, ElemId)> {
        // An extend of an extend of itself is refused when compiled; the
        // bound is for one that is not.
        for _ in 0..1024 {
            let follows = match self.compiled.plans.templates[t.index()].row(e).body {
                Body::Choice(c) => {
                    let def = &self.compiled.plans.choices[c.index()];
                    def.follows
                        .filter(|_| !def.reactive && def.follow_pick.is_none())
                }
                _ => None,
            };
            let next = match follows {
                Some(p) => self.site_of(p, scope, t)?,
                None => self.shown_from(scope, t, e)?,
            };
            match next {
                Some(at) => (scope, t, e) = at,
                None => return Ok((scope, t, e)),
            }
        }
        Err(Self::draws_unknown())
    }

    fn draws_unknown() -> Error {
        Error::Unsupported(
            "showing again what is drawn, where what it shows is not made yet: write it after what it shows"
                .into(),
        )
    }

    /// The element reference `p`, read from template `t` in `scope`, names:
    /// its scope, template and place. By its names and iterations alone,
    /// whether it is built yet or not; through a pick, once it is. None for
    /// a pick there isn't (`$o[2]` of a select of none).
    fn site_of(
        &mut self,
        p: RefId,
        scope: ScopeId,
        t: TemplateId,
    ) -> Result<Option<(ScopeId, TemplateId, ElemId)>> {
        let plans = self.compiled.plans;
        let plan = &plans.refs[p.index()];
        let indexed = |s: &Step| matches!(s, Step::Iter(ip) if !ip.is_dynamic());
        let named = plan
            .steps
            .iter()
            .all(|s| matches!(s, Step::Elem(_)) || indexed(s));
        if named && matches!(plan.steps.last(), Some(Step::Elem(_))) {
            let (mut s, mut at) = (scope, t);
            for _ in 0..plan.hops {
                s = self.scopes[s].0;
                at = plans.templates[at.index()]
                    .parent
                    .ok_or_else(Self::draws_unknown)?
                    .0;
            }
            let mut x = ElemId::new(0);
            for step in &plan.steps {
                match step {
                    Step::Elem(e) => x = *e,
                    // The scope of that iteration, made or not.
                    Step::Iter(ip) => {
                        let k = u32::try_from(self.index_value(ip, scope))
                            .map_err(|_| Self::draws_unknown())?;
                        let Body::Repeat { template } = plans.templates[at.index()].row(x).body
                        else {
                            return Err(Self::draws_unknown());
                        };
                        s = self.scope_for(s, self.repeat_node(at, x), k);
                        at = template;
                    }
                    _ => unreachable!("only names and iterations"),
                }
            }
            return Ok(Some((s, at, x)));
        }
        let c = match self.resolve(p, scope)? {
            (Resolved::Comp(c), None) => c,
            (Resolved::Missing, _) => return Ok(None),
            _ => return Err(Self::draws_unknown()),
        };
        let inst = self
            .instances
            .get(self.comp_instance[c.index()].index())
            .ok_or_else(Self::draws_unknown)?;
        Ok(Some((inst.scope, inst.template, inst.elem)))
    }

    /// The element whose body scope `s` is of, when that element shows
    /// another again: a repeat's iteration, a case or a pick.
    pub(super) fn shown_again(&mut self, at: (TemplateId, ElemId), s: ScopeId) {
        let row = self.compiled.plans.templates[at.0.index()].row(at.1);
        let choice = match row.body {
            Body::Choice(c) => Some(&self.compiled.plans.choices[c.index()]),
            _ => None,
        };
        let p = match choice {
            Some(def) if !def.reactive => def.follows.filter(|_| def.follow_pick.is_none()),
            // A case is a copy of its element, not outlined again, but in
            // an extend of the conditional.
            Some(def)
                if def.follows.is_some() && (def.follow_held || row.source() == NodeId::NONE) =>
            {
                None
            }
            _ => {
                let bare = row.node != NodeId::NONE
                    && self.compiled.dast.kind(row.node) == crate::dast::NodeKind::Macro;
                row.extend.filter(|_| {
                    row.source() != NodeId::NONE
                        && !row.cloned
                        && (row.copy != crate::dast::CopyKind::Copy || bare)
                })
            }
        };
        if let Some(p) = p {
            self.shown.insert(s, (at.0, at.1, p));
        }
    }

    /// The counterpart of the element at `(scope, t, e)` in what the
    /// innermost scope shown again that holds it shows; None when none
    /// does.
    fn shown_from(
        &mut self,
        scope: ScopeId,
        t: TemplateId,
        e: ElemId,
    ) -> Result<Option<(ScopeId, TemplateId, ElemId)>> {
        if self.shown.is_empty() {
            return Ok(None);
        }
        // Up to it: each body passed, innermost first, with the element
        // whose it is and its scope's level.
        let mut up: Vec<(ElemId, TemplateId, NodeId, u32)> = Vec::new();
        let (mut s, mut at) = (scope, t);
        let (owner, p) = loop {
            if s == ScopeId::DOCUMENT {
                return Ok(None);
            }
            let (parent, node, k) = self.scopes[s];
            let Some((pt, pe)) = self.compiled.plans.templates[at.index()].parent else {
                return Ok(None);
            };
            up.push((pe, at, node, k));
            let found = self.shown.get(&s).copied();
            (s, at) = (parent, pt);
            if let Some((ot, oe, p)) = found {
                debug_assert_eq!((ot, oe), (pt, pe));
                break (oe, p);
            }
        };
        let Some((mut their_scope, mut theirs, y)) = self.site_of(p, s, at)? else {
            return Ok(None);
        };
        let mut first = Some(y);
        debug_assert_eq!(up.last().map(|u| u.0), Some(owner));
        for (pe, below, node, k) in up.into_iter().rev() {
            // What a copy writes itself has none: its own.
            let Some(y) = first.take().or_else(|| self.counterpart(at, pe, theirs)) else {
                return Ok(None);
            };
            let plans = self.compiled.plans;
            // One written in the DoenetML both are outlined from is keyed
            // by its node in both; the owner and one made have their own.
            let written = plans.templates[at.index()].row(pe).node;
            let their_node = if written != NodeId::NONE
                && plans.templates[theirs.index()].row(y).node == written
            {
                node
            } else {
                self.repeat_node(theirs, y)
            };
            let body = match (
                &plans.templates[at.index()].row(pe).body,
                &plans.templates[theirs.index()].row(y).body,
            ) {
                (Body::Repeat { .. }, Body::Repeat { template }) => Some(*template),
                (Body::Choice(a), Body::Choice(b)) => plans.choices[a.index()]
                    .branches
                    .iter()
                    .position(|&x| x == below)
                    .and_then(|i| plans.choices[b.index()].branches.get(i).copied()),
                _ => None,
            };
            theirs = body.ok_or_else(Self::draws_unknown)?;
            their_scope = self.scope_for(their_scope, their_node, k);
            at = below;
        }
        Ok(self
            .counterpart(t, e, theirs)
            .map(|y| (their_scope, theirs, y)))
    }

    /// The element of template `theirs` that element `x` of template `own`
    /// is, both outlined from the same DoenetML: of its node and type, in
    /// its place where it can be.
    fn counterpart(&self, own: TemplateId, x: ElemId, theirs: TemplateId) -> Option<ElemId> {
        let templates = &self.compiled.plans.templates;
        let mine = templates[own.index()].row(x);
        let n = templates[theirs.index()].elems.len();
        let same = |y: ElemId| {
            let row = templates[theirs.index()].row(y);
            row.node == mine.node && row.component_type == mine.component_type
        };
        if x.index() < n && same(x) {
            return Some(x);
        }
        (mine.node != NodeId::NONE)
            .then(|| ElemId::below(n).find(|&y| same(y)))
            .flatten()
    }

    /// The start of a load-time choice's stream: the document seed mixed
    /// with the element's stable key and the stable levels of the scope it
    /// sits in, so it draws the same way in every build and in
    /// every version of the document that keeps the element's key.
    ///
    /// Inside a section with a `<variantControl>`, the section's variant
    /// seed takes the document seed's place (ADR 0085).
    pub(super) fn seeded_stream(&self, scope: ScopeId, t: TemplateId, e: ElemId) -> u64 {
        let key = self.compiled.plans.templates[t.index()].sealed.elems[e.index()].key;
        let seed = self.enclosing_seed(scope, t, e);
        let mut h = splitmix(seed ^ 0x5eed_5e1e_c7ed_0001);
        h = splitmix(h ^ stable_hash(self.compiled.plans.keys.key_text(key).as_bytes()));
        let mut s = scope;
        while s != ScopeId::DOCUMENT {
            let (parent, n, k) = self.scopes[s];
            let level = self.compiled.plans.keys.scope_level(n, k).to_string();
            h = splitmix(h ^ stable_hash(level.as_bytes()));
            s = parent;
        }
        h
    }
}

/// FNV-1a: a hash of bytes that no Rust release or platform changes.
pub(crate) fn stable_hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    })
}

pub(crate) fn splitmix(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}
