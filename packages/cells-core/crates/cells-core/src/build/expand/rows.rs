//! Rows: each entry of a list whose entries are its own (a value list's, a
//! list operator's, a sampler's) is a component of the entry's type, a
//! child of the list, whose ports alias the entry's cells (ADR 0041,
//! decision 4). A renderer draws it, and a reference names it, as any
//! component. An entry that is the list's element child as it stands is
//! that child.

use super::*;
use crate::components::MadeRowProp;

/// Expand, rows: the entries of a list as components.
impl<'c> Builder<'c> {
    /// Give every stamped list whose entries are its own its rows, as its
    /// children: the element child an entry is (`ElemPlan::entry_elems`),
    /// else a row made for it.
    pub(in crate::build) fn expand_rows(&mut self) {
        for i in 0..self.instances.len() {
            let inst = self.instances[i];
            let comp = inst.comp;
            // A list over a value that joins several has an item an
            // iteration, no rows; each finds the piece it comes from.
            let ty = self.components.component_type[comp.index()];
            if ty.is_over_value()
                || ty.lists_iterations_points()
                || ty.plays(Role::WrittenTexts)
                || ty.plays(Role::WrittenBooleans)
            {
                let pieces = self.compiled.plans.templates[inst.template.index()]
                    .plan(inst.elem)
                    .entry_elems
                    .clone();
                for (k, x) in pieces {
                    if let EntryOf::Piece(p) = x {
                        self.list_piece(comp, k as usize, p, inst.scope);
                    }
                }
                continue;
            }
            if self.components.component_type[comp.index()]
                .entry_row()
                .is_none()
                || (self.components.component_type[comp.index()].holds_list_points()
                    && self.compiled.plans.templates[inst.template.index()]
                        .plan(inst.elem)
                        .points_from_elsewhere(
                            self.compiled.plans.templates[inst.template.index()]
                                .row(inst.elem)
                                .copy,
                        ))
                || self.compiled.plans.templates[inst.template.index()]
                    .plan(inst.elem)
                    .keeps_children
            {
                continue;
            }
            let elems = self.compiled.plans.templates[inst.template.index()]
                .plan(inst.elem)
                .entry_elems
                .clone();
            let rows: Vec<(u32, CompIdx)> = elems
                .iter()
                .filter_map(|&(k, x)| match x {
                    EntryOf::Elem(x) => Some((k, self.scope_comps[inst.scope.index()][x.index()])),
                    EntryOf::StyleOf(_)
                    | EntryOf::MayBeNone
                    | EntryOf::Constrained(_)
                    | EntryOf::HiddenWith(_)
                    | EntryOf::Piece(_)
                    | EntryOf::Operand(_) => None,
                })
                .collect();
            let none: Vec<u32> = elems
                .iter()
                .filter(|(_, x)| *x == EntryOf::MayBeNone)
                .map(|&(k, _)| k)
                .collect();
            self.rows_of(comp, &rows, &none);
            self.row_givers(inst, false);
        }
        for i in 0..self.instances.len() {
            let inst = self.instances[i];
            let plan = self.compiled.plans.templates[inst.template.index()].plan(inst.elem);
            let copy = self.compiled.plans.templates[inst.template.index()]
                .row(inst.elem)
                .copy;
            if plan.extend.is_some()
                && !copy.unlinked()
                && plan.entry_elems.is_empty()
                && !plan.keeps_children
            {
                self.rows_placed_as(inst.comp, self.components.referent[inst.comp.index()]);
            }
        }
    }

    /// The made rows of `copy`, a copy of list `of` or an extend of it, are
    /// drawn where `of`'s are (LISTS-1.4, #5799).
    pub(in crate::build) fn rows_placed_as(&mut self, copy: CompIdx, of: CompIdx) {
        if of == CompIdx::NONE || of == copy {
            return;
        }
        for k in 0..self.components.child_count[copy.index()] {
            // One written there (a cobweb's `<label>`) is placed by its plan.
            if let (Some(row), Some(from)) = (self.row_at(copy, k), self.row_at(of, k))
                && self.comp_instance[row.index()].is_none()
            {
                self.row_placed_as(copy, row, from);
            }
        }
    }

    /// What gives the rows of the lists that name an item a collect gathers
    /// (`<list>$c[1] 7</list>`), once the collects have gathered.
    pub(in crate::build) fn gathered_row_givers(&mut self) {
        for inst in std::mem::take(&mut self.rows_waiting) {
            self.row_givers(inst, true);
        }
    }

    /// The style, the hide, the pieces and the operands of the rows of
    /// `inst`, a list, by the references its entries are: those naming what
    /// a collect gathers (`gathered`), or the others, the list then kept
    /// where it has any of those.
    fn row_givers(&mut self, inst: Instance, gathered: bool) {
        let comp = inst.comp;
        let elems = self.compiled.plans.templates[inst.template.index()]
            .plan(inst.elem)
            .entry_elems
            .clone();
        // The place of a row among the entries its reference gives:
        // how many rows before it the same reference gave in a run.
        let mut run: Option<(RefId, u32, u32)> = None;
        for &(k, x) in &elems {
            if let EntryOf::StyleOf(p)
            | EntryOf::HiddenWith(p)
            | EntryOf::Piece(p)
            | EntryOf::Operand(p) = x
                && self.compiled.plans.refs[p.index()].names_gathered() != gathered
            {
                if !gathered && self.rows_waiting.last().is_none_or(|w| w.comp != comp) {
                    self.rows_waiting.push(inst);
                }
                continue;
            }
            match x {
                EntryOf::StyleOf(p) => self.row_style(comp, k as usize, p, inst.scope),
                EntryOf::HiddenWith(p) => {
                    let j = match run {
                        Some((q, last, j)) if q == p && last + 1 == k => j + 1,
                        _ => 0,
                    };
                    run = Some((p, k, j));
                    self.row_hidden_with(comp, k as usize, j, p, inst.scope);
                }
                EntryOf::Piece(p) => self.list_piece(comp, k as usize, p, inst.scope),
                EntryOf::Operand(p) => self.operand(comp, k as usize, p, inst.scope),
                EntryOf::Constrained(used) => {
                    if let Some(row) = self.row_at(comp, k)
                        && let Some(pi) =
                            self.components.component_type[row.index()].prop_index("constraintUsed")
                        && let Some(from) = self.slot_or_const(comp, used.index())
                    {
                        let s = self.slot(row, pi);
                        self.set_source(s, BuiltSource::Alias(from));
                    }
                }
                EntryOf::Elem(_) | EntryOf::MayBeNone => {}
            }
        }
        // Not where an operand is what a collect gathers, which the template
        // graph can't read before it gathers (as `operand_flags` there).
        let operands = elems.iter().filter_map(|(_, x)| match x {
            EntryOf::Operand(p) => Some(*p),
            _ => None,
        });
        let mut any = false;
        if !gathered
            && operands
                .inspect(|_| any = true)
                .all(|p| !self.compiled.plans.refs[p.index()].names_gathered())
            && any
        {
            self.operand_flags(comp, inst.scope);
            self.operand_anchors(comp, inst.scope, &elems);
        }
    }

    /// The rows of `comp`, a list that orders its operands (a `<sort>`),
    /// each the operand its order puts there, as the document runs: each
    /// made row's `fixed`, `fixLocation`, `draggable` and the
    /// `styleNumber` it writes are that operand's (INHERITANCE-1.6,
    /// LISTS-1.4, #4430, #2982, #5784), where every
    /// operand is a component of the row's type.
    fn operand_flags(&mut self, comp: CompIdx, scope: ScopeId) {
        let Some(operands) = self.components.operands.get(&comp) else {
            return;
        };
        // An operand that is an entry of a list (`$l[1]`) is that list's
        // row there.
        let operands = operands.clone();
        let Some(ops) = operands
            .iter()
            .map(|o| match *o {
                Some((of, None)) => Some(of),
                Some((list, Some(j))) => {
                    let s = self.components.child_start[list.index()] as usize;
                    let c = self.components.child_count[list.index()] as usize;
                    self.components.child_list[s..s + c]
                        .get(j as usize)
                        .and_then(|e| e.as_comp())
                }
                None => None,
            })
            .collect::<Option<Vec<CompIdx>>>()
        else {
            return;
        };
        let shape = self.components.shape(comp);
        let n = self.slots().n_public(comp);
        let Some(i) = shape.sequence_position("componentOrder") else {
            return;
        };
        let order: Vec<usize> = shape.sequence_slots(n, i).collect();
        let s = self.components.child_start[comp.index()] as usize;
        let c = self.components.child_count[comp.index()] as usize;
        let rows: Vec<CompIdx> = self.components.child_list[s..s + c]
            .iter()
            .filter_map(|e| e.as_comp())
            .collect();
        if ops.is_empty() || rows.len() != order.len() || rows.len() != ops.len() {
            return;
        }
        let ty = self.components.component_type[rows[0].index()];
        // Made rows of one type alone; an operand may be of another
        // (a `<math>` read into a math value), its flag by name.
        if rows.iter().any(|&r| {
            self.components.component_type[r.index()] != ty
                || self.components.dast_node[r.index()] != NodeId::NONE
        }) {
            return;
        }
        for name in ["fixed", "fixLocation", "draggable", "styleNumber"] {
            // Only where the source writes or names it, as a reference
            // plans it (`Planning::flag_given`).
            let given =
                self.compiled.dast.mentions_part(name) || self.compiled.dast.writes_attr(name);
            let Some(pi) = ty.prop_index(name).filter(|_| given) else {
                continue;
            };
            let Some(flags) = ops
                .iter()
                .map(|&of| {
                    // A style number is the operand's where it, or its list,
                    // writes one, else the sort's (LISTS-1.5, #5784).
                    let of = match name == "styleNumber" {
                        true => match self.style_giver(of) {
                            Some(giver) if giver == of => self.flag_holder(of, name),
                            Some(list) => list,
                            None => comp,
                        },
                        false => self.flag_holder(of, name),
                    };
                    let ty = self.components.component_type[of.index()];
                    // One whose slots are not made yet (an iteration's) has
                    // none to read.
                    let at = self.slot_or_const(of, ty.prop_index(name)?)?;
                    (at.index() < self.slot_comp.len()).then_some(at)
                })
                .collect::<Option<Vec<SlotId>>>()
            else {
                continue;
            };
            // Every operand's the same constant, the row's own too: as it
            // stands.
            let constant = |b: &Self, s: SlotId| match b.sources[s.index()] {
                BuiltSource::Const(v) => Some(v.to_bits()),
                _ => None,
            };
            let first = constant(self, flags[0]);
            if first.is_some()
                && flags.iter().all(|&f| constant(self, f) == first)
                && rows
                    .iter()
                    .all(|&r| constant(self, self.slot(r, pi)) == first)
            {
                continue;
            }
            for (&row, &at) in rows.iter().zip(&order) {
                let index = self.slot(comp, at);
                let chosen = self.choose_over(index, &flags, false, scope);
                let s = self.slot(row, pi);
                self.set_source(s, BuiltSource::Alias(chosen));
            }
        }
    }

    /// Whose flag `name` operand `of` has: its own, or, for a row a list
    /// made for a reference (`$l[1]` in `<list>$l[1] $l[2]</list>`), that
    /// of what the reference names, as a reference to that row's flag
    /// plans it (`written_entry_ref`, #3844). The template graph finds the
    /// same (`Stamp::flag_holder`).
    fn flag_holder(&self, of: CompIdx, name: &str) -> CompIdx {
        let mut of = of;
        for _ in 0..8 {
            if self.components.dast_node[of.index()] != NodeId::NONE
                || self.components.component_type[of.index()]
                    .prop_index(name)
                    .is_none()
            {
                return of;
            }
            let Some(next) = self.source_of_row(of) else {
                return of;
            };
            if next == of
                || (self.components.component_type[next.index()])
                    .prop_index(name)
                    .is_none()
            {
                return of;
            }
            of = next;
        }
        of
    }

    /// What row `c`, one a list made for a reference, is made for: the
    /// component it names, or the row of the list it names an entry of.
    pub(super) fn source_of_row(&self, c: CompIdx) -> Option<CompIdx> {
        let table = &self.components;
        let list = table.parent[c.index()];
        if table.dast_node[c.index()] != NodeId::NONE
            || list == CompIdx::NONE
            || table.shape(list).entry_row().is_none()
        {
            return None;
        }
        if let Some(&(list, j)) = table.row_of_entry.get(&c) {
            let s = table.child_start[list.index()] as usize;
            let n = table.child_count[list.index()] as usize;
            return table.child_list[s..s + n].get(j as usize)?.as_comp();
        }
        table.settings_from.get(&c).copied()
    }

    /// Piece `k` (0-based) of capped list `comp` is what reference `p`
    /// names (`EntryOf::Piece`).
    fn list_piece(&mut self, comp: CompIdx, k: usize, p: RefId, scope: ScopeId) {
        let Ok((named, None)) = self.resolve(p, scope) else {
            return;
        };
        let Ok(of) = self.single_component(named, p) else {
            return;
        };
        let pieces = self.components.pieces.entry(comp).or_default();
        if pieces.len() <= k {
            pieces.resize(k + 1, None);
        }
        pieces[k] = Some(of);
    }

    /// Operand `k` (0-based) of list `comp` is what reference `p` names, a
    /// component or an entry of a list (`EntryOf::Operand`).
    fn operand(&mut self, comp: CompIdx, k: usize, p: RefId, scope: ScopeId) {
        let of = match self.resolve(p, scope) {
            Ok((named, None)) => {
                if let Resolved::Iter(around, _) = named
                    && !self.names_an_item(p)
                {
                    let at = (comp, k as u32);
                    self.components.operand_around.insert(at, around);
                }
                match self.single_component(named, p) {
                    Ok(of) => {
                        // What stands for a conditional written there is
                        // hidden with it, or with what its case holds.
                        let choice = self.components.parent[of.index()];
                        if self.comp_choice.contains_key(&choice) && !self.is_reference(p) {
                            let at = (comp, k as u32);
                            self.components.operand_around.insert(at, choice);
                        }
                        (of, None)
                    }
                    Err(_) => return,
                }
            }
            Ok((Resolved::Comp(list), Some(rp))) => match self.entry_named(rp.sel, p) {
                Some(j) => (list, Some(j)),
                // A prop shows by its owner's settings (ADR 0107), but a
                // whole number by none (#4562).
                None if !rp.of.prop_is_integer(&rp.name()) => (list, None),
                None => return,
            },
            _ => return,
        };
        let operands = self.components.operands.entry(comp).or_default();
        if operands.len() <= k {
            operands.resize(k + 1, None);
        }
        operands[k] = Some(of);
    }

    /// Whether reference `p` is written as one (`$cc`), not planned for an
    /// element.
    fn is_reference(&self, p: RefId) -> bool {
        self.compiled
            .dast
            .is_macro(self.compiled.plans.refs[p.index()].node)
    }

    /// Whether an index written in reference `p` names one item alone
    /// (`$r[1]`), not the whole its items are read from (`$r`).
    fn names_an_item(&self, p: RefId) -> bool {
        let node = self.compiled.plans.refs[p.index()].node;
        let dast = self.compiled.dast;
        dast.is_macro(node) && dast.macro_has_index(node)
    }

    /// Row `k` (0-based) of list `comp`, made, is hidden while the
    /// component reference `p` names is, or while that component's own
    /// row `j` is (`EntryOf::HiddenWith`, #4278), or the choice that picks
    /// the component.
    fn row_hidden_with(&mut self, comp: CompIdx, k: usize, j: u32, p: RefId, scope: ScopeId) {
        let s = self.components.child_start[comp.index()] as usize;
        let n = self.components.child_count[comp.index()] as usize;
        let Some(row) = self.components.child_list[s..s + n]
            .get(k)
            .and_then(|e| e.as_comp())
        else {
            return;
        };
        let Ok((named, None)) = self.resolve(p, scope) else {
            return;
        };
        let mut around = None;
        let of = match named {
            Resolved::Comp(of) => {
                // A choice of one stands for what it picks (LISTS-2.4).
                match self.shown_child_comps(of)[..] {
                    [one] if self.comp_choice.contains_key(&of) => {
                        around = Some(of);
                        one
                    }
                    _ => of,
                }
            }
            // A pick of a select, hidden with the select too unless an
            // index names the pick alone (`$s[1]`, INHERITANCE-2.4).
            Resolved::Iter(of, _) => {
                around = (!self.names_an_item(p)).then_some(of);
                match self.single_component(named, p) {
                    Ok(one) => one,
                    Err(_) => return,
                }
            }
            _ => return,
        };
        if row != of {
            self.components.hidden_with.insert(row, (of, j));
            if let Some(choice) = around {
                self.components.hidden_around.insert(row, choice);
            }
        }
        // An entry of a list written in it that is a vector written there:
        // the row is from that vector (#5313).
        if let Some(x) = self.entry_elem_comp(of, j) {
            self.row_of_vector(comp, row, x);
        }
        if let Some(x) = self.row_at(of, j) {
            self.row_placed_as(comp, row, x);
        }
    }

    /// Row `j` (0-based) of list `list`.
    fn row_at(&self, list: CompIdx, j: u32) -> Option<CompIdx> {
        self.components.component_type[list.index()].entry_row()?;
        let s = self.components.child_start[list.index()] as usize;
        let n = self.components.child_count[list.index()] as usize;
        self.components.child_list[s..s + n]
            .get(j as usize)?
            .as_comp()
    }

    /// Whether a constraint applied to made row `row`, a point, is as of
    /// `of`, the one its entry comes from (#5309).
    fn row_constrained_as(&mut self, row: CompIdx, of: CompIdx) {
        let at = |b: &Self, c: CompIdx| {
            b.components.component_type[c.index()].prop_index("constraintUsed")
        };
        if row != of
            && self.components.dast_node[row.index()] == NodeId::NONE
            && let (Some(pi), Some(q)) = (at(self, row), at(self, of))
            && let Some(from) = self.slot_or_const(of, q)
        {
            let s = self.slot(row, pi);
            if Some(s) != self.elided {
                self.set_source(s, BuiltSource::Alias(from));
            }
        }
    }

    /// Made row `row` of list `comp`, a value, is drawn where the component
    /// its entry comes from, `of`, is, and dragged as it is (LISTS-1.4,
    /// #5799); held where the list is too (INHERITANCE-1.1).
    fn row_placed_as(&mut self, comp: CompIdx, row: CompIdx, of: CompIdx) {
        self.row_constrained_as(row, of);
        if !self.graphs || row == of || self.components.dast_node[row.index()] != NodeId::NONE {
            return;
        }
        let ty = self.components.component_type[row.index()];
        let of_ty = self.components.component_type[of.index()];
        let list_ty = self.components.component_type[comp.index()];
        let holds = [0, 1].map(|f| (ty.hold_prop(f), list_ty.hold_prop(f)));
        for pi in ty.row_place() {
            let s = self.slot(row, pi);
            // One nothing reads has no slot of its own.
            if Some(s) == self.elided {
                continue;
            }
            let Some(from) = ty
                .row_place_of(of_ty, pi)
                .and_then(|q| self.slot_or_const(of, q))
            else {
                continue;
            };
            let held = holds
                .iter()
                .find_map(|&(at, held)| held.filter(|_| at == Some(pi)))
                .filter(|&held| !self.planned_const(comp, held))
                .filter(|_| !self.comp_instance[comp.index()].is_none())
                .and_then(|held| self.slot_or_const(comp, held));
            let source = match held {
                Some(held) => self.op_source(
                    OpSpec::Vec(crate::program::VecOp::Reduce {
                        op: crate::program::Reduction::Any,
                        n: 2,
                    }),
                    &[held, from],
                ),
                None if holds.iter().any(|&(at, held)| {
                    at == Some(pi) && held.is_some_and(|h| self.planned_true(comp, h))
                }) =>
                {
                    BuiltSource::Const(1.0)
                }
                None => BuiltSource::Alias(from),
            };
            self.set_source(s, source);
        }
        // What the list holds is held in it, not in its component: where a
        // graph draws it, so it is no constant.
        let Some(first) = ty.anchor_props().map(|at| self.slot(row, at[0])) else {
            return;
        };
        if self.ends_constant(first) {
            return;
        }
        for (_, held) in holds {
            let Some(held) = held else { continue };
            let flag = match (
                self.planned_true(comp, held),
                self.planned_const(comp, held) || self.comp_instance[comp.index()].is_none(),
            ) {
                (true, _) => self.const_slot(1.0),
                (_, true) => continue,
                _ => match self.slot_or_const(comp, held) {
                    Some(flag) => flag,
                    None => continue,
                },
            };
            self.entry_flags.push((row, flag, ty.spares_but_anchor()));
        }
    }

    /// Whether what slot `s` names, through aliases, is a constant.
    fn ends_constant(&self, mut s: SlotId) -> bool {
        for _ in 0..self.sources.len() {
            match self.sources[s.index()] {
                BuiltSource::Alias(next) if next != s => s = next,
                BuiltSource::Const(_) => return true,
                _ => return Some(s) == self.elided,
            }
        }
        false
    }

    /// Whether port `pi` of `c` is planned as the constant true.
    fn planned_true(&self, c: CompIdx, pi: usize) -> bool {
        let i = self.comp_instance[c.index()];
        if i.is_none() {
            return false;
        }
        let inst = self.instances[i.index()];
        let tpl = &self.compiled.plans.templates[inst.template.index()];
        matches!(
            tpl.plan(inst.elem).props.get(pi),
            Some(Source::Leaf(Leaf::Const(v))) if *v == 1.0
        )
    }

    /// The rows of `comp`, a sort or a shuffle a graph draws: each at the
    /// anchor of the operand its order puts there, a component; one of no
    /// component where the list keeps it (LISTS-1.4, #5799).
    fn operand_anchors(&mut self, comp: CompIdx, scope: ScopeId, elems: &[(u32, EntryOf)]) {
        let ty = self.components.component_type[comp.index()];
        if ty.prop_index("rowAnchors").is_none() || self.keeps_no_anchors(comp) {
            return;
        }
        let shape = self.components.shape(comp);
        let n = self.slots().n_public(comp);
        let Some(i) = shape.sequence_position("componentOrder") else {
            return;
        };
        let order: Vec<usize> = shape.sequence_slots(n, i).collect();
        let s = self.components.child_start[comp.index()] as usize;
        let c = self.components.child_count[comp.index()] as usize;
        let rows: Vec<CompIdx> = self.components.child_list[s..s + c]
            .iter()
            .filter_map(|e| e.as_comp())
            .collect();
        if rows.len() != order.len()
            || rows
                .iter()
                .any(|&r| self.components.dast_node[r.index()] != NodeId::NONE)
        {
            return;
        }
        let mut ops: Vec<Option<CompIdx>> = vec![None; rows.len()];
        for &(k, x) in elems {
            let EntryOf::Operand(p) = x else { continue };
            let of = match self.resolve(p, scope) {
                Ok((named, None)) => self.single_component(named, p).ok(),
                Ok((Resolved::Comp(list), Some(rp))) => {
                    (self.entry_named(rp.sel, p)).and_then(|j| self.row_at(list, j))
                }
                _ => None,
            };
            if let Some(op) = ops.get_mut(k as usize) {
                *op = of;
            }
        }
        // Each operand's anchor, of one that has any.
        let anchors: Vec<Option<[SlotId; 2]>> = (ops.iter())
            .map(|&of| {
                let of = of?;
                let ty = self.components.component_type[of.index()];
                let at = ty.anchor_props().filter(|_| !ty.is_input())?;
                let [x, y] = at.map(|q| self.slot_or_const(of, q));
                Some([x?, y?])
            })
            .collect();
        if anchors.iter().all(Option::is_none) {
            return;
        }
        for (&row, &at) in rows.iter().zip(&order) {
            let ty = self.components.component_type[row.index()];
            let Some(to) = ty.anchor_props() else { return };
            // Where the list keeps it: both, from the pair's first.
            let first = self.slot(row, to[0]);
            if to.iter().any(|&pi| Some(self.slot(row, pi)) == self.elided) {
                continue;
            }
            let kept = std::mem::replace(&mut self.sources[first.index()], BuiltSource::Unset);
            let x = self.anon_slot(kept, scope);
            let y = self.anon_slot(BuiltSource::VecOut(x, 1), scope);
            let mut items = [Vec::new(), Vec::new()];
            for from in &anchors {
                let from = from.unwrap_or([x, y]);
                items[0].push(from[0]);
                items[1].push(from[1]);
            }
            let index = self.slot(comp, at);
            for (pi, items) in to.into_iter().zip(items) {
                let chosen = self.choose_over(index, &items, false, scope);
                let s = self.slot(row, pi);
                self.set_source(s, BuiltSource::Alias(chosen));
            }
        }
    }

    /// The element written as entry `j` (0-based) of list `list`, where
    /// it is one.
    fn entry_elem_comp(&self, list: CompIdx, j: u32) -> Option<CompIdx> {
        let i = self.comp_instance[list.index()];
        if i.is_none() {
            return None;
        }
        let inst = self.instances[i.index()];
        let plan = self.compiled.plans.templates[inst.template.index()].plan(inst.elem);
        plan.entry_elems.iter().find_map(|&(k, x)| match x {
            EntryOf::Elem(x) if k == j => Some(self.scope_comps[inst.scope.index()][x.index()]),
            _ => None,
        })
    }

    /// Row `k` (0-based) of list `comp`, made, takes the `styleNumber` of
    /// the component reference `p` names, where it is of the row's type
    /// (`EntryOf::StyleOf`), as the template graph gives it, and that
    /// component's display settings after its own and the list's.
    fn row_style(&mut self, comp: CompIdx, k: usize, p: RefId, scope: ScopeId) {
        let s = self.components.child_start[comp.index()] as usize;
        let n = self.components.child_count[comp.index()] as usize;
        let Some(row) = self.components.child_list[s..s + n]
            .get(k)
            .and_then(|e| e.as_comp())
        else {
            return;
        };
        let named = match self.resolve(p, scope) {
            Ok((named, None)) => named,
            // An entry of a list (`$l[2]`).
            Ok((Resolved::Comp(list), Some(rp))) => {
                // A credit, which shows by a setting of its own.
                if rp.of.credit_digits(rp.sel).is_some() {
                    self.components.settings_from.entry(row).or_insert(list);
                    self.components.prop_of.insert(row, rp.name());
                }
                if let Some(j) = self.entry_named(rp.sel, p) {
                    self.components.row_of_entry.insert(row, (list, j));
                    if let Some(of) = self.row_at(list, j) {
                        self.row_placed_as(comp, row, of);
                    }
                }
                return;
            }
            _ => return,
        };
        // Its value's source, whose display settings it shows by after
        // its own and the list's (LISTS-1.5, #4658): of an iteration, the
        // one component it holds.
        if let Ok(of) = self.single_component(named.clone(), p) {
            self.components.settings_from.entry(row).or_insert(of);
            self.row_placed_as(comp, row, of);
        }
        let Resolved::Comp(of) = named else {
            return;
        };
        let ty = self.components.component_type[row.index()];
        let of_ty = self.components.component_type[of.index()];
        // The style its source writes, else the list's (LISTS-1.5): not the
        // one its source has where that sits (#5783).
        let list_ty = self.components.component_type[comp.index()];
        let styled = self.style_giver(of).is_some_and(|giver| giver == of);
        let style = match styled {
            true => of_ty.style_prop().and_then(|at| self.slot_or_const(of, at)),
            false => list_ty
                .style_prop()
                .and_then(|at| self.slot_or_const(comp, at)),
        };
        for pi in ty.row_settings() {
            let from = match style {
                Some(_) if Some(pi) == ty.style_prop() => style,
                _ => (ty.row_setting_of(of_ty, pi)).and_then(|q| self.slot_or_const(of, q)),
            };
            if let Some(from) = from {
                let s = self.slot(row, pi);
                self.set_source(s, BuiltSource::Alias(from));
            }
        }
        self.row_of_vector(comp, row, of);
    }

    /// Row `row` of list `comp`, a vector of a list of vectors whose entry
    /// is vector `of` (one a reference names, or one written in a list
    /// that gives the entry): from `of`'s tail, which a drag of its tail
    /// moves, its head that tail and its displacement, and as draggable
    /// and held as `of` is (#4856, #4920, #5313).
    fn row_of_vector(&mut self, comp: CompIdx, row: CompIdx, of: CompIdx) {
        let ty = self.components.component_type[row.index()];
        let list_ty = self.components.component_type[comp.index()];
        if list_ty.prop_index("rowTails").is_none()
            || self.components.component_type[of.index()] != ty
        {
            return;
        }
        let (Some(tx), Some(tyy), Some(hx), Some(hy), &[x, y]) = (
            ty.prop_index("tailX"),
            ty.prop_index("tailY"),
            ty.prop_index("headX"),
            ty.prop_index("headY"),
            &ty.entry_ports()[..],
        ) else {
            return;
        };
        for (tail, head, offset) in [(tx, hx, x), (tyy, hy, y)] {
            let (start, offset) = (self.slot(of, tail), self.slot(row, offset));
            let by = crate::program::PairBy::Offset;
            let pair = OpSpec::Vec(crate::program::VecOp::Pair { by, dim: 1 });
            let source = self.op_source(pair, &[start, offset]);
            let s = self.slot(row, tail);
            self.set_source(s, source);
            let h = self.slot(row, head);
            self.set_source(h, BuiltSource::VecOut(s, 1));
        }
        let holds = [0, 1].map(|f| ty.hold_prop(f)).into_iter().flatten();
        for pi in ["draggable", "headDraggable", "tailDraggable"]
            .into_iter()
            .filter_map(|d| ty.prop_index(d))
            .chain(holds)
        {
            if let Some(from) = self.slot_or_const(of, pi) {
                let s = self.slot(row, pi);
                self.set_source(s, BuiltSource::Alias(from));
            }
        }
    }

    /// Whether port `pi` of `c` is planned as a constant.
    fn planned_const(&self, c: CompIdx, pi: usize) -> bool {
        let i = self.comp_instance[c.index()];
        if i.is_none() {
            return false;
        }
        let inst = self.instances[i.index()];
        let tpl = &self.compiled.plans.templates[inst.template.index()];
        matches!(
            tpl.plan(inst.elem).props.get(pi),
            Some(Source::Leaf(Leaf::Const(_)))
        )
    }

    /// Whether `c` keeps where none of its rows was dragged
    /// (`rowAnchors`): a list or a sort no graph draws (#4378), a copy of
    /// one, or a stand-in for such alone.
    pub(super) fn keeps_no_anchors(&self, c: CompIdx) -> bool {
        let Some(pi) = self.components.component_type[c.index()].prop_index("rowAnchors") else {
            return true;
        };
        if self.planned_const(c, pi) {
            return true;
        }
        if let Some(members) = self.stand_ins.get(&c) {
            return members.iter().all(|&m| self.keeps_no_anchors(m));
        }
        let of = self.components.referent[c.index()];
        if of != CompIdx::NONE && of != c {
            return self.keeps_no_anchors(of);
        }
        matches!(self.sources[self.slot(c, pi).index()], BuiltSource::Alias(at)
            if Some(at) == self.missing)
    }

    /// Port `pi` of `c`: its slot, or the constant planned for it where a
    /// pruned build gives the constant no slot (ADR 0126, decision 3).
    pub(in crate::build) fn slot_or_const(&mut self, c: CompIdx, pi: usize) -> Option<SlotId> {
        let at = self.slot(c, pi);
        if Some(at) != self.elided {
            let mut end = at;
            while let BuiltSource::Alias(next) = self.sources[end.index()]
                && next != end
            {
                end = next;
            }
            if Some(end) != self.elided {
                return Some(at);
            }
            // An extend's, of a port its source has no slot for: what that is
            // planned as.
            let of = self.components.referent[c.index()];
            return (of != CompIdx::NONE && of != c)
                .then(|| self.slot_or_const(of, pi))
                .flatten();
        }
        let i = self.comp_instance[c.index()];
        if i.is_none() {
            return None;
        }
        let inst = self.instances[i.index()];
        let tpl = &self.compiled.plans.templates[inst.template.index()];
        match tpl.plan(inst.elem).props.get(pi) {
            Some(Source::Leaf(Leaf::Const(v))) => Some(self.const_slot(*v)),
            _ => None,
        }
    }

    /// Make the rows of list `comp`, its children from now on, before what
    /// it keeps beside them ([`ComponentType::keeps_beside_rows`]): entry `k`
    /// (0-based) is the component `elems` pairs with it, else a made row
    /// of the list's entry type whose entry ports alias the entry's slots. The rows
    /// `none` names (0-based) are points that may be none.
    pub(in crate::build) fn rows_of(
        &mut self,
        comp: CompIdx,
        elems: &[(u32, CompIdx)],
        none: &[u32],
    ) {
        let shape = self.components.shape(comp);
        let Some(row) = shape.entry_row() else {
            return;
        };
        let list_ty = self.components.component_type[comp.index()];
        let as_math = list_ty.row_as_math(row);
        let row = if as_math { Role::MathValue.ty() } else { row };
        let n = self.slots().n_public(comp);
        let scope = self.components.scope[comp.index()];
        let ports = row.entry_ports();
        let mut kids = Vec::with_capacity(shape.list_len(n));
        for k in 1..=shape.list_len(n) {
            if let Some(&(_, c)) = elems.iter().find(|(j, _)| *j as usize + 1 == k) {
                kids.push(ChildEntry::comp(c));
                continue;
            }
            let m = self.new_component(
                row,
                StrId::NONE,
                comp,
                NodeId::NONE,
                scope,
                row.prop_defs().len(),
            );
            for (j, &pi) in ports.iter().enumerate() {
                let entry = self.slot(comp, shape.list_slot(n, k, j).expect("an entry's slot"));

                let s = self.slot(m, pi);
                let source = if as_math {
                    self.op_source(
                        OpSpec::Sym(SymKind::NumberAsMath {
                            writes: false,
                            symbolic: false,
                        }),
                        &[entry],
                    )
                } else {
                    BuiltSource::Alias(entry)
                };
                self.set_source(s, source);
            }
            // Where a sort or a shuffle keeps where its rows were dragged
            // (#4378): this row's anchor is its `k`-th, and a drag writes it
            // there.
            // Where no graph draws them, it keeps none (a constant).
            if let (Some(list), Some(x), Some(y)) = (
                list_ty.prop_index("rowAnchors"),
                row.prop_index("anchorX"),
                row.prop_index("anchorY"),
            ) && !self.keeps_no_anchors(comp)
            {
                // Keyed by the operand the row shows, its place in
                // `componentOrder`, so a dragged row's anchor follows its
                // entry when the order changes, as the current core moves
                // a replacement with its state.
                let operand = shape
                    .sequence_position("componentOrder")
                    .map(|i| shape.sequence_slots(n, i))
                    .and_then(|r| r.clone().nth(k - 1).filter(|&s| s < r.end));
                let list = self.slot(comp, list);
                let k = match operand {
                    Some(at) => self.slot(comp, at),
                    None => self.const_slot(k as f64),
                };
                let sx = self.slot(m, x);
                let source = self.op_source(OpSpec::Sym(SymKind::RowAnchor), &[list, k]);
                self.set_source(sx, source);
                let sy = self.slot(m, y);
                self.set_source(sy, BuiltSource::VecOut(sx, 1));
            }
            // A vector of a list of vectors: its tail the `k`-th of the
            // list's `rowTails`, the origin until a drag moves it, and its
            // tail and head the pair its tail and its displacement make, so a
            // drag of its head writes the entry and one of its tail moves it
            // alone (#4856). Where no graph draws them, the origin.
            if let (Some(tails), Some(tx), Some(ty), Some(hx), Some(hy), &[x, y]) = (
                list_ty.prop_index("rowTails"),
                row.prop_index("tailX"),
                row.prop_index("tailY"),
                row.prop_index("headX"),
                row.prop_index("headY"),
                &ports[..],
            ) && !self.planned_const(comp, tails)
            {
                let (tails, k) = (self.slot(comp, tails), self.const_slot(k as f64));
                let source = self.op_source(OpSpec::Sym(SymKind::RowAnchor), &[tails, k]);
                let ax = self.anon_slot(source, scope);
                let ay = self.anon_slot(BuiltSource::VecOut(ax, 1), scope);
                for (start, offset, tail, head) in [(ax, x, tx, hx), (ay, y, ty, hy)] {
                    let offset = self.slot(m, offset);
                    let by = crate::program::PairBy::Offset;
                    let pair = OpSpec::Vec(crate::program::VecOp::Pair { by, dim: 1 });
                    let source = self.op_source(pair, &[start, offset]);
                    let tail = self.slot(m, tail);
                    self.set_source(tail, source);
                    let head = self.slot(m, head);
                    self.set_source(head, BuiltSource::VecOut(tail, 1));
                }
                for d in ["draggable", "headDraggable", "tailDraggable"] {
                    if let Some(pi) = row.prop_index(d) {
                        let s = self.slot(m, pi);
                        self.set_source(s, BuiltSource::Const(1.0));
                    }
                }
            }
            // An entry of a list of points or vectors written as text is
            // held as the list is, and drawn in its style (#5308).
            if list_ty.entry_row().is_some() && row.entry_ports().len() == 2 {
                let style = (row.style_prop()).zip(list_ty.style_prop());
                let holds = (0..2).map(|f| (row.hold_prop(f), list_ty.hold_prop(f)));
                for pair in holds.chain([style.unzip()]) {
                    if let (Some(pi), Some(of)) = pair {
                        let s = self.slot(m, pi);
                        let source = match self.slot_or_const(comp, of) {
                            Some(from) => BuiltSource::Alias(from),
                            None => BuiltSource::Const(0.0),
                        };
                        self.set_source(s, source);
                    }
                }
            }
            // Not state: a made row has no essential key; what else its
            // type has, it has not.
            for pi in 0..row.prop_defs().len() {
                let s = self.slot(m, pi);
                if matches!(self.sources[s.index()], BuiltSource::Unset) {
                    let source = if Some(pi) == row.prop_index("hide") {
                        match shape.row_hide_slot(n, k) {
                            Some(h) => BuiltSource::Alias(self.slot(comp, h)),
                            None => BuiltSource::Const(0.0),
                        }
                    } else if Some(pi) == row.prop_index("numDimensions") {
                        // A point of two coordinates (#2989), or none
                        // (`EntryOf::MayBeNone`).
                        if none.contains(&(k as u32 - 1))
                            && let [x, y] = ports[..]
                        {
                            let coords = [self.slot(m, x), self.slot(m, y)];
                            let either = self.op_slot(OpSpec::BlankTo, &coords, scope);
                            let two = self.const_slot(2.0);
                            self.op_source(OpSpec::BlankWith, &[either, two])
                        } else {
                            BuiltSource::Const(2.0)
                        }
                    } else if let Some(j) = ["headX", "headY"]
                        .iter()
                        .position(|&h| row.prop_index(h) == Some(pi))
                    {
                        // A vector of a list of vectors: its displacement
                        // from the origin (row 70).
                        let entry = shape.list_slot(n, k, j).expect("an entry's slot");
                        BuiltSource::Alias(self.slot(comp, entry))
                    } else if row.prop_index("headX").is_some()
                        && [
                            "tailX",
                            "tailY",
                            "draggable",
                            "headDraggable",
                            "tailDraggable",
                        ]
                        .iter()
                        .any(|&d| row.prop_index(d) == Some(pi))
                    {
                        // Its tail the origin; not dragged (row 70).
                        BuiltSource::Const(0.0)
                    } else if Some(pi) == row.prop_index("magnitude")
                        && let [x, y] = ports[..]
                    {
                        // A vector's, of its displacement (#5313).
                        let [x, y] = [x, y].map(|pi| self.slot(m, pi));
                        let (two, none) = (self.const_slot(2.0), self.missing_slot());
                        let magnitude = OpSpec::Vec(crate::program::VecOp::Magnitude);
                        self.op_source(magnitude, &[two, x, y, none, none])
                    } else if let Some(v) = row.point_row_default(list_ty, pi) {
                        BuiltSource::Const(v)
                    } else if self.graphs && row.anchor_props().is_some_and(|at| at.contains(&pi)) {
                        // Of no component: at the origin (graph.anchor).
                        BuiltSource::Const(0.0)
                    } else if let Some(of) = row.made_row_prop(list_ty, pi) {
                        match of {
                            MadeRowProp::Of(lp) => BuiltSource::Alias(self.slot(comp, lp)),
                            MadeRowProp::Const(v) => BuiltSource::Const(v),
                        }
                    } else {
                        BuiltSource::Alias(self.missing_slot())
                    };
                    self.set_source(s, source);
                }
            }
            kids.push(ChildEntry::comp(m));
        }
        let start = self.components.child_start[comp.index()] as usize;
        let held = self.components.child_count[comp.index()] as usize;
        kids.extend(
            (self.components.child_list[start..start + held].iter())
                .filter_map(|k| k.as_comp())
                .filter(|k| list_ty.keeps_beside_rows(self.components.component_type[k.index()]))
                .map(ChildEntry::comp),
        );
        self.set_children(comp, &kids);
    }

    /// The row an entry step `index` on prop `prop` of component `c` names
    /// (`$l[2]`): the list's child at that place, when `c` has rows, the
    /// prop is its list and the index names an entry; None for any other,
    /// and for an index by a cell, which only a value is read through.
    pub(in crate::build) fn entry_row_of(
        &self,
        c: CompIdx,
        prop: Option<RefProp>,
        index: &IndexPlan,
        scope: ScopeId,
    ) -> Option<CompIdx> {
        if index.is_dynamic() {
            return None;
        }
        let rows = self.entry_rows_of(c, prop)?;
        let k = usize::try_from(self.index_value(index, scope)).ok()?;
        rows.get(k.checked_sub(1)?).copied().flatten()
    }

    /// The rows the entries of prop `prop` of component `c` are, in order,
    /// when `c` has rows and the prop is its list.
    pub(in crate::build) fn entry_rows_of(
        &self,
        c: CompIdx,
        prop: Option<RefProp>,
    ) -> Option<Vec<Option<CompIdx>>> {
        self.components.component_type[c.index()].entry_row()?;
        if prop.map(|p| p.sel) != Some(PropSel::At(PropAt::List)) {
            return None;
        }
        let s = self.components.child_start[c.index()] as usize;
        let n = self.components.child_count[c.index()] as usize;
        let rows = &self.components.child_list[s..s + n];
        Some(rows.iter().map(|k| k.as_comp()).collect())
    }
}
