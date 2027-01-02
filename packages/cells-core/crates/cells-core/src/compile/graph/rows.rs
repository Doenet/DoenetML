//! Rows, stamped as a build makes them (`build/expand/rows.rs`): each entry
//! of a list whose entries are its own is a component of the entry's type,
//! a child of the list, its ports aliasing the entry's (ADR 0041,
//! decision 4); an entry that is the list's element child as it stands is
//! that child.

use super::walk::At;
use super::*;
use crate::order::InOrder;

/// Stamping, rows: the entries of a list as components.
impl<'c> Stamp<'c> {
    /// Give every live list whose entries are its own its rows, as its
    /// children.
    pub(super) fn expand_rows(&mut self) {
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            self.hides_by_entry(t, e, false);
            if self.component_type(Comp::Elem(t, e)).entry_row().is_none()
                || (self.component_type(Comp::Elem(t, e)).holds_list_points()
                    && self.c.plans.templates[t.index()]
                        .plan(e)
                        .points_from_elsewhere(self.c.plans.templates[t.index()].row(e).copy))
                || self.c.plans.templates[t.index()].plan(e).keeps_children
            {
                continue;
            }
            self.context = self.c.plans.templates[t.index()].row(e).node;
            let entries = &self.c.plans.templates[t.index()].plan(e).entry_elems;
            let elems: Vec<(u32, Comp)> = entries
                .iter()
                .filter_map(|&(k, x)| match x {
                    EntryOf::Elem(x) => Some((k, Comp::Elem(t, x))),
                    EntryOf::StyleOf(_)
                    | EntryOf::MayBeNone
                    | EntryOf::Constrained(_)
                    | EntryOf::HiddenWith(_)
                    | EntryOf::Piece(_)
                    | EntryOf::Operand(_) => None,
                })
                .collect();
            let none: Vec<u32> = entries
                .iter()
                .filter(|(_, x)| *x == EntryOf::MayBeNone)
                .map(|&(k, _)| k)
                .collect();
            let kids = self.rows_of(Comp::Elem(t, e), t, &elems, &none);
            self.elem_children.insert((t, e), kids);
            self.row_givers(t, e, false);
        }
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            let plan = self.c.plans.templates[t.index()].plan(e);
            if plan.extend.is_some()
                && !self.c.plans.templates[t.index()].row(e).copy.unlinked()
                && plan.entry_elems.is_empty()
                && !plan.keeps_children
                && let Some(&of) = self.extends.get(&(t, e))
                && let Some(rows) = self.elem_children.get(&(t, e)).cloned()
            {
                self.rows_placed_as(Comp::Elem(t, e), &rows, of);
            }
        }
    }

    /// The made rows `rows` of `copy`, a copy of list `of` or an extend of
    /// it, are drawn where `of`'s are, as the build has it (#5799).
    pub(super) fn rows_placed_as(&mut self, copy: Comp, rows: &[Comp], of: Comp) {
        if of == copy || self.component_type(copy).entry_row().is_none() {
            return;
        }
        for (k, &row) in rows.iter().enumerate() {
            if let Some(from) = self.row_at(of, k as u32) {
                self.row_placed_as(copy, row, from);
            }
        }
    }

    /// What gives the rows of the lists that name an item a collect gathers
    /// (`<list>$c[1] 7</list>`), once the collects have gathered.
    pub(super) fn gathered_row_givers(&mut self) {
        for (t, e) in std::mem::take(&mut self.rows_waiting) {
            self.context = self.c.plans.templates[t.index()].row(e).node;
            self.row_givers(t, e, true);
        }
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            self.hides_by_entry(t, e, true);
        }
    }

    /// Element `e` of template `t` hides by the entry of a list it extends
    /// or is a repeat's item for, if any: one of a list a collect gathers
    /// (`gathered`), or of another.
    fn hides_by_entry(&mut self, t: TemplateId, e: ElemId, gathered: bool) {
        let c = self.c;
        if let Some(p) = (c.plans.templates[t.index()].plan(e).settings()).map(|s| s.from)
            && !c.plans.refs[p.index()].entries.is_empty()
            && c.plans.refs[p.index()].names_gathered() == gathered
            && let (At::Comp(list), Some(_), _) = self.resolve(p, t)
        {
            self.view_reads_hides(list);
        }
    }

    /// The hides and the styles of the rows of list `e` of template `t`, by
    /// the references its entries are: those naming what a collect gathers
    /// (`gathered`), or the others, the list then kept where it has any of
    /// those.
    fn row_givers(&mut self, t: TemplateId, e: ElemId, gathered: bool) {
        let c = self.c;
        // Not where an operand is what a collect gathers, not read yet.
        let mut operands = (c.plans.templates[t.index()].plan(e).entry_elems)
            .iter()
            .filter_map(|(_, x)| match x {
                EntryOf::Operand(p) => Some(*p),
                _ => None,
            })
            .peekable();
        if !gathered
            && operands.peek().is_some()
            && operands.all(|p| !c.plans.refs[p.index()].names_gathered())
        {
            self.operand_flags(t, e);
            self.operand_anchors(t, e);
        }
        let mut last = None;
        // The place of a row among those its reference gives in a run, as
        // the build counts it.
        let mut run: Option<(RefId, u32, u32)> = None;
        for &(k, x) in &c.plans.templates[t.index()].plan(e).entry_elems {
            if let EntryOf::Constrained(used) = x {
                let list = Comp::Elem(t, e);
                if let Some(row) = self.row_at(list, k)
                    && let Some(pi) = self.component_type(row).prop_index("constraintUsed")
                {
                    let (s, from) = (self.slot(row, pi), self.slot(list, used.index()));
                    self.set(s, Def::Alias(from));
                }
                continue;
            }
            let (EntryOf::StyleOf(p) | EntryOf::HiddenWith(p)) = x else {
                continue;
            };
            if c.plans.refs[p.index()].names_gathered() != gathered {
                if !gathered && self.rows_waiting.last() != Some(&(t, e)) {
                    self.rows_waiting.push((t, e));
                }
                continue;
            }
            if let EntryOf::HiddenWith(_) = x {
                let j = match run {
                    Some((q, at, j)) if q == p && at + 1 == k => j + 1,
                    _ => 0,
                };
                run = Some((p, k, j));
                let resolved = self.resolve(p, t);
                if last.replace(p) != Some(p)
                    && let (At::Comp(of), None, _) = resolved
                {
                    self.view_reads_hides(of);
                }
                // An entry of a list written in it that is a vector
                // written there, as the build makes it (#5313).
                if let (At::Comp(Comp::Elem(lt, le)), None, _) = resolved
                    && let Some(&row) = self.elem_children[&(t, e)].get(k as usize)
                    && let Some(x) = c.plans.templates[lt.index()]
                        .plan(le)
                        .entry_elems
                        .iter()
                        .find_map(|&(i, x)| match x {
                            EntryOf::Elem(x) if i == j => Some(x),
                            _ => None,
                        })
                {
                    self.row_of_vector(Comp::Elem(t, e), row, Comp::Elem(lt, x));
                }
                if let (At::Comp(of), None, _) = resolved
                    && let Some(&row) = self.elem_children[&(t, e)].get(k as usize)
                    && let Some(x) = self.row_at(of, j)
                {
                    self.row_placed_as(Comp::Elem(t, e), row, x);
                }
                continue;
            }
            // A row a reference gives takes the style of what it names
            // (`EntryOf::StyleOf`), as the build gives it.
            let Some(&row) = self.elem_children[&(t, e)].get(k as usize) else {
                continue;
            };
            let of = match self.resolve(p, t) {
                (At::Comp(of), None, _) => of,
                (At::Comp(list), Some(rp), _) => {
                    let plan = &c.plans.refs[p.index()];
                    if let ([entry], None, PropSel::At(PropAt::List)) =
                        (&plan.entries[..], plan.then, rp.sel)
                        && let Some(j) = entry.index.constant_value()
                        && let Ok(j) = u32::try_from(j - 1)
                        && let Some(of) = self.row_at(list, j)
                    {
                        self.row_placed_as(Comp::Elem(t, e), row, of);
                    }
                    continue;
                }
                _ => continue,
            };
            self.row_placed_as(Comp::Elem(t, e), row, of);
            let ty = self.component_type(row);
            let of_ty = self.component_type(of);
            // The style its source writes, else the list's (LISTS-1.5).
            let list = Comp::Elem(t, e);
            let giver = match self.style_giver(of) {
                Some(giver) if giver == of => of,
                _ => list,
            };
            let style = (self.component_type(giver).style_prop()).map(|at| self.slot(giver, at));
            for pi in ty.row_settings() {
                let from = match style {
                    Some(_) if Some(pi) == ty.style_prop() => style,
                    _ => (ty.row_setting_of(of_ty, pi)).map(|q| self.slot(of, q)),
                };
                if let Some(from) = from {
                    let s = self.slot(row, pi);
                    self.set(s, Def::Alias(from));
                }
            }
            self.row_of_vector(Comp::Elem(t, e), row, of);
        }
    }

    /// Row `j` (0-based) of list `list`, as the build's.
    fn row_at(&mut self, list: Comp, j: u32) -> Option<Comp> {
        self.component_type(list).entry_row()?;
        self.children(list).get(j as usize).copied()
    }

    /// Whether a constraint applied to made row `row`, a point, is as of
    /// `of`, the one its entry comes from, as the build has it (#5309).
    fn row_constrained_as(&mut self, row: Comp, of: Comp) {
        let at = |b: &Self, c| b.component_type(c).prop_index("constraintUsed");
        if row != of
            && matches!(row, Comp::Made(_))
            && let (Some(pi), Some(q)) = (at(self, row), at(self, of))
            && self.has_port(of, q)
        {
            let (s, from) = (self.slot(row, pi), self.slot(of, q));
            self.set(s, Def::Alias(from));
        }
    }

    /// Made row `row` of list `list`, a value, is drawn where
    /// the component its entry comes from, `of`, is, and dragged as it is,
    /// as the build has it (#5799).
    fn row_placed_as(&mut self, list: Comp, row: Comp, of: Comp) {
        self.row_constrained_as(row, of);
        if !self.graphs || row == of || matches!(row, Comp::Elem(..)) {
            return;
        }
        let (ty, of_ty) = (self.component_type(row), self.component_type(of));
        let list_ty = self.component_type(list);
        let holds = [0, 1].map(|f| (ty.hold_prop(f), list_ty.hold_prop(f)));
        for pi in ty.row_place() {
            let Some(q) = (ty.row_place_of(of_ty, pi)).filter(|&q| self.has_port(of, q)) else {
                continue;
            };
            let from = self.slot(of, q);
            let held = holds
                .iter()
                .find_map(|&(at, held)| held.filter(|_| at == Some(pi)));
            let planned = held.and_then(|h| self.planned_hold(list, h));
            let def = match (held, planned) {
                (Some(h), None) if self.has_port(list, h) => {
                    let any = GraphOp::Spec(OpSpec::Vec(crate::program::VecOp::Reduce {
                        op: crate::program::Reduction::Any,
                        n: 2,
                    }));
                    Def::op(any, vec![self.slot(list, h), from])
                }
                (_, Some(1.0)) => Def::Const(Known::of(1.0)),
                _ => Def::Alias(from),
            };
            let s = self.slot(row, pi);
            self.set(s, def);
        }
        let Some(mut first) = ty.anchor_props().map(|at| self.slot(row, at[0])) else {
            return;
        };
        while let Def::Alias(next) = self.g.defs[first.index()] {
            first = next;
        }
        if matches!(self.g.defs[first.index()], Def::Const(_)) {
            return;
        }
        // What the list holds is held in it, not in its component.
        for (_, held) in holds {
            let Some(held) = held else { continue };
            let flag = match self.planned_hold(list, held) {
                Some(1.0) => self.constant(1.0),
                Some(_) => continue,
                None if self.has_port(list, held) => self.slot(list, held),
                None => continue,
            };
            self.entry_flags.push((row, flag, ty.spares_but_anchor()));
        }
    }

    /// The constant flag `pi` of `list` is planned as; 0 of a copy, whose
    /// rows are held as its source's.
    fn planned_hold(&self, list: Comp, pi: usize) -> Option<f64> {
        let Comp::Elem(t, e) = list else {
            return Some(0.0);
        };
        match self.c.plans.templates[t.index()].plan(e).props.get(pi) {
            Some(Source::Leaf(Leaf::Const(v))) => Some(*v),
            _ => None,
        }
    }

    /// Whether `c` keeps where none of its rows was dragged, as the
    /// build's [`keeps_no_anchors`](crate::build) has it (#4378).
    pub(super) fn keeps_no_anchors(&self, c: Comp) -> bool {
        let Some(pi) = self.component_type(c).prop_index("rowAnchors") else {
            return true;
        };
        let mut at = self.slot(c, pi);
        loop {
            match self.g.nodes[at.index()] {
                Node {
                    template,
                    kind: NodeKind::Port { elem, port },
                } => {
                    let plan = self.c.plans.templates[template.index()].plan(elem);
                    let own = plan.props.get(port as usize);
                    if matches!(own, Some(Source::Leaf(Leaf::Const(_)))) {
                        return true;
                    }
                }
                Node {
                    kind: NodeKind::Made { made, .. },
                    ..
                } => {
                    if let MadeKind::StandIn { members } = &self.g.made[made as usize].kind {
                        return members.iter().all(|&m| self.keeps_no_anchors(m));
                    }
                }
                _ => {}
            }
            match self.g.defs[at.index()] {
                Def::Alias(next) if next != at => at = next,
                _ => return Some(at) == self.missing,
            }
        }
    }

    /// The rows of list `e` of template `t`, a sort or a shuffle a graph
    /// draws: each at the anchor of the operand its order puts there, as
    /// the build has it (#5799).
    fn operand_anchors(&mut self, t: TemplateId, e: ElemId) {
        let c = self.c;
        let list = Comp::Elem(t, e);
        let plan = c.plans.templates[t.index()].plan(e);
        if (self.component_type(list).prop_index("rowAnchors")).is_none()
            || self.keeps_no_anchors(list)
        {
            return;
        }
        let Some(rows) = self.elem_children.get(&(t, e)).cloned() else {
            return;
        };
        let (shape, n) = (self.shape(list), self.n_public(list));
        let Some(i) = shape.sequence_position("componentOrder") else {
            return;
        };
        let order: Vec<usize> = shape.sequence_slots(n, i).collect();
        if rows.len() != order.len() || rows.iter().any(|r| matches!(r, Comp::Elem(..))) {
            return;
        }
        let mut ops: Vec<Option<Comp>> = vec![None; rows.len()];
        for &(k, x) in &plan.entry_elems {
            let EntryOf::Operand(p) = x else { continue };
            let of = match self.resolve(p, t) {
                (At::Comp(of), None, _) => Some(of),
                (At::Comp(of), Some(rp), _) => {
                    let plan = &c.plans.refs[p.index()];
                    match (&plan.entries[..], plan.then, rp.sel) {
                        ([entry], None, PropSel::At(PropAt::List)) => (entry.index)
                            .constant_value()
                            .and_then(|j| u32::try_from(j - 1).ok())
                            .and_then(|j| self.row_at(of, j)),
                        _ => None,
                    }
                }
                _ => None,
            };
            if let Some(op) = ops.get_mut(k as usize) {
                *op = of;
            }
        }
        let anchors: Vec<Option<[GraphNode; 2]>> = (ops.iter())
            .map(|&of| {
                let of = of?;
                let ty = self.component_type(of);
                let at = ty.anchor_props().filter(|_| !ty.is_input())?;
                at.iter().all(|&q| self.has_port(of, q)).then_some(())?;
                Some(at.map(|q| self.slot(of, q)))
            })
            .collect();
        if anchors.iter().all(Option::is_none) {
            return;
        }
        for (&row, &at) in rows.iter().zip(&order) {
            let Some(to) = self.component_type(row).anchor_props() else {
                return;
            };
            let first = self.slot(row, to[0]);
            let kept = self.g.defs[first.index()].clone();
            let x = self.value(t, kept);
            let y = self.value(t, Def::VecOut(x, 1));
            let mut items = [Vec::new(), Vec::new()];
            for from in &anchors {
                let from = from.unwrap_or([x, y]);
                items[0].push(from[0]);
                items[1].push(from[1]);
            }
            let index = self.slot(list, at);
            for (pi, items) in to.into_iter().zip(items) {
                let chosen = self.choose_over(index, &[], &items, &[], false, t);
                let s = self.slot(row, pi);
                self.set(s, Def::Alias(chosen));
            }
        }
    }

    /// Row `row` of list `list`, a vector of a list of vectors whose entry
    /// is vector `of`: from its tail, its head that tail and its
    /// displacement, as draggable and held as it is, as the build makes it
    /// (#4856, #4920, #5313).
    fn row_of_vector(&mut self, list: Comp, row: Comp, of: Comp) {
        let ty = self.component_type(row);
        if self.component_type(list).prop_index("rowTails").is_none()
            || self.component_type(of) != ty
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
            let s = self.slot(row, tail);
            self.set(s, Def::op(GraphOp::Spec(pair), vec![start, offset]));
            let h = self.slot(row, head);
            self.set(h, Def::VecOut(s, 1));
        }
        let holds = [0, 1].map(|f| ty.hold_prop(f)).into_iter().flatten();
        for pi in ["draggable", "headDraggable", "tailDraggable"]
            .into_iter()
            .filter_map(|d| ty.prop_index(d))
            .chain(holds)
        {
            let (s, from) = (self.slot(row, pi), self.slot(of, pi));
            self.set(s, Def::Alias(from));
        }
    }

    /// The rows of list `e` of template `t` that orders its operands (a
    /// `<sort>`): each made row's `fixed`, `fixLocation`, `draggable` and
    /// written `styleNumber` are the operand's its order puts there, as the
    /// build makes them
    /// (`operand_flags` there).
    fn operand_flags(&mut self, t: TemplateId, e: ElemId) {
        let c = self.c;
        let list = Comp::Elem(t, e);
        let Some(rows) = self.elem_children.get(&(t, e)).cloned() else {
            return;
        };
        let mut operands: Vec<(u32, RefId)> = (c.plans.templates[t.index()].plan(e).entry_elems)
            .iter()
            .filter_map(|&(k, x)| match x {
                EntryOf::Operand(p) => Some((k, p)),
                _ => None,
            })
            .collect();
        operands.order_by_key(|&(k, _)| k);
        let mut ops = Vec::with_capacity(operands.len());
        for (_, p) in operands {
            match self.resolve(p, t) {
                (At::Comp(of), None, _) => ops.push(of),
                (At::Comp(of), Some(rp), _) => {
                    let plan = &c.plans.refs[p.index()];
                    let j = match (&plan.entries[..], plan.then, rp.sel) {
                        ([entry], None, PropSel::At(PropAt::List)) => entry.index.constant_value(),
                        _ => None,
                    };
                    let Some(row) = j
                        .and_then(|j| usize::try_from(j - 1).ok())
                        .and_then(|j| self.children(of).get(j).copied())
                    else {
                        return;
                    };
                    ops.push(row);
                }
                _ => return,
            }
        }
        let (shape, n) = (self.shape(list), self.n_public(list));
        let Some(i) = shape.sequence_position("componentOrder") else {
            return;
        };
        let order: Vec<usize> = shape.sequence_slots(n, i).collect();
        if ops.is_empty() || rows.len() != order.len() || rows.len() != ops.len() {
            return;
        }
        let ty = self.component_type(rows[0]);
        // Made rows of one type alone, as the build's; an operand's flag by
        // name.
        if rows
            .iter()
            .any(|&r| self.component_type(r) != ty || matches!(r, Comp::Elem(..)))
        {
            return;
        }
        for name in ["fixed", "fixLocation", "draggable", "styleNumber"] {
            // Only where the source writes or names it, as a reference
            // plans it (`Planning::flag_given`).
            let given = self.c.dast.mentions_part(name) || self.c.dast.writes_attr(name);
            let Some(pi) = ty.prop_index(name).filter(|_| given) else {
                continue;
            };
            let Some(flags) = ops
                .iter()
                .map(|&of| {
                    // A style number is the operand's where it, or its list,
                    // writes one, else the sort's, as the build's.
                    let of = match name == "styleNumber" {
                        true => match self.style_giver(of) {
                            Some(giver) if giver == of => self.flag_holder(of, name),
                            Some(around) => around,
                            None => list,
                        },
                        false => self.flag_holder(of, name),
                    };
                    let pi = self.component_type(of).prop_index(name)?;
                    self.has_port(of, pi).then(|| self.slot(of, pi))
                })
                .collect::<Option<Vec<GraphNode>>>()
            else {
                continue;
            };
            // Every operand's the same constant, the row's own too, as the
            // build leaves it.
            let constant = |g: &Self, s: GraphNode| match g.g.defs[s.index()] {
                Def::Const(k) => Some(k),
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
                let index = self.slot(list, at);
                let chosen = self.choose_over(index, &[], &flags, &[], false, t);
                let s = self.slot(row, pi);
                self.set(s, Def::Alias(chosen));
            }
        }
    }

    /// Whose flag `name` operand `of` has, as the build finds it
    /// (`Builder::flag_holder`): its own, or, for a row a list made for a
    /// reference (`$l[1]` in `<list>$l[1] $l[2]</list>`), that of what the
    /// reference names (#3844).
    fn flag_holder(&mut self, of: Comp, name: &str) -> Comp {
        let mut of = of;
        for _ in 0..8 {
            if matches!(of, Comp::Elem(..)) || self.component_type(of).prop_index(name).is_none() {
                return of;
            }
            let Some(next) = self.source_of_row(of) else {
                return of;
            };
            if next == of || self.component_type(next).prop_index(name).is_none() {
                return of;
            }
            of = next;
        }
        of
    }

    /// What row `c`, one a list made for a reference, is made for, as the
    /// build finds it (`Builder::source_of_row`).
    fn source_of_row(&mut self, c: Comp) -> Option<Comp> {
        let (Comp::Elem(t, e), k) = self.row_of.get(&c).copied()? else {
            return None;
        };
        let p = (self.c.plans.templates[t.index()].plan(e).entry_elems)
            .iter()
            .find_map(|&(j, x)| match x {
                EntryOf::StyleOf(p) if j as usize + 1 == k => Some(p),
                _ => None,
            })?;
        match self.resolve(p, t) {
            (At::Comp(c), None, _) => Some(c),
            (At::Comp(list), Some(rp), _) => {
                let plan = &self.c.plans.refs[p.index()];
                let j = match (&plan.entries[..], plan.then, rp.sel) {
                    ([entry], None, PropSel::At(PropAt::List)) => entry.index.constant_value()?,
                    _ => return None,
                };
                let j = usize::try_from(j - 1).ok()?;
                self.children(list).get(j).copied()
            }
            _ => None,
        }
    }

    /// What gives `c` a style before what it sits in does, as the build
    /// finds it (`Builder::style_giver`): `c` itself, or the list it is an
    /// entry of.
    pub(super) fn style_giver(&mut self, c: Comp) -> Option<Comp> {
        if self.gives_style(c) {
            return Some(c);
        }
        let list = match self.row_of.get(&c) {
            Some(&(list, _)) => list,
            None => *self.entry_in.get(&c)?,
        };
        self.gives_style(list).then_some(list)
    }

    /// Whether `c`, or what it refers to or a row is made for, writes a
    /// `styleNumber`.
    fn gives_style(&mut self, c: Comp) -> bool {
        let mut at = c;
        for _ in 0..64 {
            let next = match at {
                Comp::Elem(t, e) => {
                    let plans = &self.c.plans;
                    if plans.writes_style(self.c.dast, t, e) {
                        return true;
                    }
                    let extend = plans.templates[t.index()].plan(e).extend;
                    // As the build: a collect may not have gathered it yet.
                    if extend.is_some_and(|p| plans.names_gathered(p)) {
                        return true;
                    }
                    match self.extends.get(&(t, e)).copied() {
                        Some(of) => Some(of),
                        None => extend
                            .and_then(|p| self.extend_referent(p, t, e))
                            .map(|(of, _)| of),
                    }
                }
                Comp::Made(_) if self.row_of.contains_key(&at) => self.source_of_row(at),
                // A `$ref`'s, whose every port is what it names'.
                Comp::Made(_) => (self.component_type(at).style_prop())
                    .filter(|&pi| self.has_port(at, pi))
                    .and_then(|pi| match self.g.defs[self.slot(at, pi).index()] {
                        Def::Alias(n) => self.comp_of(n).map(|(of, _)| of),
                        _ => None,
                    }),
            };
            match next {
                Some(of) if of != at => at = of,
                _ => return false,
            }
        }
        false
    }

    /// The view reads the hides of list `c`'s entries where they show
    /// elsewhere (`hidden_with`, `entry_of`): a capped list's hide
    /// sequence and own-hide sequence, as the build keeps them live.
    pub(super) fn view_reads_hides(&mut self, c: Comp) {
        let (shape, n) = (self.shape(c), self.n_public(c));
        for pi in shape.hide_slots(n).chain(shape.own_hide_slots(n)) {
            let s = self.slot(c, pi);
            self.g.view_reads.push(s);
        }
    }

    /// The view reads the style overrides written as a reference
    /// (`lineWidth="$w"`, `Document::selected_style`), of an element that
    /// is not drawn too: a copy that is takes its source's.
    pub(super) fn view_reads_style_overrides(&mut self) {
        let plans = self.c.plans;
        if plans.style_overrides.is_empty() {
            return;
        }
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            let node = plans.templates[t.index()].row(e).node;
            for &(_, port) in plans.style_overrides.get(&node).into_iter().flatten() {
                // A clone made whole has its original's ports alone.
                if self.has_port(Comp::Elem(t, e), port.index()) {
                    let read = self.g.port(t, e, port.index());
                    self.g.view_reads.push(read);
                }
            }
        }
    }

    /// The view reads the hides of what gives a list of values its entries
    /// (`EntryOf`): the component named or written there, what it holds and
    /// extends, and the repeat or select it is an item of, as the build
    /// keeps them live (`Components::givers`).
    pub(super) fn view_reads_givers(&mut self) {
        let mut givers = std::mem::take(&mut self.picked);
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            let plans = self.c.plans;
            for &(_, x) in &plans.templates[t.index()].plan(e).entry_elems {
                let (EntryOf::HiddenWith(p) | EntryOf::Piece(p) | EntryOf::Operand(p)) = x else {
                    continue;
                };
                // What stands for a conditional written there, which hides it.
                let named = &plans.refs[p.index()];
                if let (EntryOf::Operand(_), Some(Step::Iface(cid, _))) = (x, named.steps.last())
                    && !self.c.dast.is_macro(named.node)
                {
                    let (t, e) = plans.choices[cid.index()].at;
                    givers.push(Comp::Elem(t, e));
                }
                match self.resolve(p, t).0 {
                    At::Comp(of) => givers.push(of),
                    At::Iter(of) => {
                        givers.extend(self.root_children(of));
                        let around = plans.templates[of.index()].parent;
                        givers.extend(around.map(|(t, e)| Comp::Elem(t, e)));
                    }
                    At::Missing | At::Chosen { .. } => {}
                }
            }
        }
        let mut seen = HashSet::default();
        while let Some(c) = givers.pop() {
            if !seen.insert(c) {
                continue;
            }
            // A stand-in has the ports read of it alone.
            if let Some(pi) = self.component_type(c).prop_index("hide")
                && self.has_port(c, pi)
            {
                let hide = self.slot(c, pi);
                // A constant one is read from what is written.
                if !matches!(self.g.defs[hide.index()], Def::Const(_)) {
                    self.g.view_reads.push(hide);
                }
            }
            // Whether a case is shown, so what it holds gives the entry.
            if let Some(pi) = self.component_type(c).gate_prop()
                && self.has_port(c, pi)
            {
                self.g.view_reads.push(self.slot(c, pi));
            }
            // How many items an input's list gives (`Document::input_items`).
            let ty = self.component_type(c);
            if ty.tag() == "mathInput"
                && self.writes(c, "list")
                && let Some(pi) = ty.prop_index("numItems")
            {
                self.g.view_reads.push(self.slot(c, pi));
            }
            givers.extend(self.children(c));
            if let Comp::Elem(t, e) = c {
                givers.extend(self.extends.get(&(t, e)).copied());
            }
        }
        // A collect's hide is its copies' too.
        for (t, e) in self.collects.clone() {
            let c = Comp::Elem(t, e);
            if self.children(c).iter().any(|k| seen.contains(k))
                && let Some(pi) = self.component_type(c).prop_index("hide")
            {
                self.g.view_reads.push(self.slot(c, pi));
            }
        }
    }

    /// The rows of list `c` of template `t`: entry `k` (0-based) is the
    /// component `elems` pairs with it, else a made row of the list's
    /// entry type whose entry ports alias the entry's. The rows `none`
    /// names (0-based) are points that may be none (`EntryOf::MayBeNone`).
    pub(super) fn rows_of(
        &mut self,
        c: Comp,
        t: TemplateId,
        elems: &[(u32, Comp)],
        none: &[u32],
    ) -> Vec<Comp> {
        let shape = self.shape(c);
        let Some(row) = shape.entry_row() else {
            return Vec::new();
        };
        // A number entry of a list of maths is a math row, as the build
        // makes it (CORE-REQUESTS row 117).
        let as_math = self.component_type(c).row_as_math(row);
        let row = if as_math { Role::MathValue.ty() } else { row };
        let list_ty = self.component_type(c);
        let mut beside = self.children(c);
        beside.retain(|&k| list_ty.keeps_beside_rows(self.component_type(k)));
        let n = self.n_public(c);
        let ports = row.entry_ports();
        let mut kids = Vec::with_capacity(shape.list_len(n));
        for k in 1..=shape.list_len(n) {
            if let Some(&(_, x)) = elems.iter().find(|(j, _)| *j as usize + 1 == k) {
                self.entry_in.insert(x, c);
                kids.push(x);
                continue;
            }
            let m = self.make(row, t, row.prop_defs().len(), MadeKind::Alias);
            for (j, &pi) in ports.iter().enumerate() {
                let entry = self.slot(c, shape.list_slot(n, k, j).expect("an entry's port"));

                let s = self.slot(Comp::Made(m), pi);
                if as_math {
                    self.set(
                        s,
                        Def::op(
                            GraphOp::Spec(OpSpec::Sym(SymKind::NumberAsMath {
                                writes: false,
                                symbolic: false,
                            })),
                            vec![entry],
                        ),
                    );
                } else {
                    self.set(s, Def::Alias(entry));
                }
            }
            // Where a sort keeps where its rows were dragged, as the build
            // has it (#4378): the anchor reads the list's anchors and the
            // operand the row shows.
            let mut done: Vec<usize> = Vec::new();
            let list_ty = self.component_type(c);
            if let (Some(list), Some(x), Some(y)) = (
                list_ty.prop_index("rowAnchors"),
                row.prop_index("anchorX"),
                row.prop_index("anchorY"),
            ) && !self.keeps_no_anchors(c)
            {
                let operand = shape
                    .sequence_position("componentOrder")
                    .map(|i| shape.sequence_slots(n, i))
                    .and_then(|r| r.clone().nth(k - 1).filter(|&s| s < r.end));
                let anchors = self.slot(c, list);
                let at = match operand {
                    Some(at) => self.slot(c, at),
                    None => self.constant(k as f64),
                };
                let sx = self.slot(Comp::Made(m), x);
                let op = Def::op(
                    GraphOp::Spec(OpSpec::Sym(SymKind::RowAnchor)),
                    vec![anchors, at],
                );
                self.set(sx, op);
                let sy = self.slot(Comp::Made(m), y);
                self.set(sy, Def::VecOut(sx, 1));
                done.extend([x, y]);
            }
            // A vector of a list of vectors: its tail the `k`-th of the
            // list's `rowTails`, and its tail and head the pair its tail and
            // its displacement make, as the build makes them (#4856).
            let tails_const = |b: &Self, pi: usize| {
                matches!(
                    c,
                    Comp::Elem(pt, pe) if matches!(
                        b.c.plans.templates[pt.index()].plan(pe).props.get(pi),
                        Some(Source::Leaf(Leaf::Const(_)))
                    )
                )
            };
            if let (Some(tails), Some(tx), Some(ty), Some(hx), Some(hy), &[x, y]) = (
                list_ty.prop_index("rowTails"),
                row.prop_index("tailX"),
                row.prop_index("tailY"),
                row.prop_index("headX"),
                row.prop_index("headY"),
                &ports[..],
            ) && !tails_const(self, tails)
            {
                let (tails, k) = (self.slot(c, tails), self.constant(k as f64));
                let ax = self.op(t, OpSpec::Sym(SymKind::RowAnchor), vec![tails, k]);
                let ay = self.value(t, Def::VecOut(ax, 1));
                for (start, offset, tail, head) in [(ax, x, tx, hx), (ay, y, ty, hy)] {
                    let offset = self.slot(Comp::Made(m), offset);
                    let by = crate::program::PairBy::Offset;
                    let pair = OpSpec::Vec(crate::program::VecOp::Pair { by, dim: 1 });
                    let ts = self.slot(Comp::Made(m), tail);
                    self.set(ts, Def::op(GraphOp::Spec(pair), vec![start, offset]));
                    let hs = self.slot(Comp::Made(m), head);
                    self.set(hs, Def::VecOut(ts, 1));
                    done.extend([tail, head]);
                }
                for d in ["draggable", "headDraggable", "tailDraggable"] {
                    if let Some(pi) = row.prop_index(d) {
                        let s = self.slot(Comp::Made(m), pi);
                        self.set(s, Def::Const(Known::of(1.0)));
                        done.push(pi);
                    }
                }
            }
            // An entry of a list of points or vectors written as text is
            // held as the list is, and drawn in its style (#5308), as the
            // build makes it.
            if list_ty.entry_row().is_some() && row.entry_ports().len() == 2 {
                let style = (row.style_prop()).zip(list_ty.style_prop());
                let holds = (0..2).map(|f| (row.hold_prop(f), list_ty.hold_prop(f)));
                for pair in holds.chain([style.unzip()]) {
                    if let (Some(pi), Some(of)) = pair {
                        let s = self.slot(Comp::Made(m), pi);
                        let def = match self.has_port(c, of) {
                            true => Def::Alias(self.slot(c, of)),
                            false => Def::Const(Known::of(0.0)),
                        };
                        self.set(s, def);
                        done.push(pi);
                    }
                }
            }
            for pi in 0..row.prop_defs().len() {
                if ports.contains(&pi) || done.contains(&pi) {
                    continue;
                }
                let s = self.slot(Comp::Made(m), pi);
                let def = if Some(pi) == row.prop_index("hide") {
                    match shape.row_hide_slot(n, k) {
                        Some(h) => Def::Alias(self.slot(c, h)),
                        None => Def::Const(Known::of(0.0)),
                    }
                } else if Some(pi) == row.prop_index("numDimensions") {
                    // A point of two coordinates (#2989), or none.
                    if none.contains(&(k as u32 - 1))
                        && let [x, y] = ports[..]
                    {
                        self.coord_count(
                            self.slot(Comp::Made(m), x),
                            self.slot(Comp::Made(m), y),
                            t,
                        )
                    } else {
                        Def::Const(Known::of(2.0))
                    }
                } else if Some(pi) == row.prop_index("magnitude")
                    && let [x, y] = ports[..]
                {
                    // A vector's, of its displacement (#5313).
                    let [x, y] = [x, y].map(|pi| self.slot(Comp::Made(m), pi));
                    let (two, none) = (self.constant(2.0), self.missing());
                    let magnitude = OpSpec::Vec(crate::program::VecOp::Magnitude);
                    Def::op(GraphOp::Spec(magnitude), vec![two, x, y, none, none])
                } else if let Some(v) = row.point_row_default(list_ty, pi) {
                    Def::Const(Known::of(v))
                } else if self.graphs && row.anchor_props().is_some_and(|at| at.contains(&pi)) {
                    // Of no component: at the origin, as the build's.
                    Def::Const(Known::of(0.0))
                } else if let Some(of) = row.made_row_prop(self.component_type(c), pi) {
                    match of {
                        crate::components::MadeRowProp::Of(lp) => Def::Alias(self.slot(c, lp)),
                        crate::components::MadeRowProp::Const(v) => Def::Const(Known::of(v)),
                    }
                } else {
                    Def::Alias(self.missing())
                };
                self.set(s, def);
            }
            self.row_of.insert(Comp::Made(m), (c, k));
            kids.push(Comp::Made(m));
        }
        kids.extend(beside);
        kids
    }
}
