//! The live walk: which slots a document must compute. It starts from the
//! roots, the slots of every prop that is an output or that the core reads
//! itself (a rendered prop, a score, an input, a prop an action reads, a
//! repeat's count, what snapping reads), and goes backward over the cells
//! the slots will make to what each needs. A cell it reaches is live. A
//! build reads which cells are live from the ports' attributes, which the
//! template graph's walk found; this walk is the tests' check of them.

use super::*;

/// The live walk: which slots a document must compute, backward from the
/// outputs and what the core reads. Run by define, over what expand made.
impl SlotCells {
    #[cfg(feature = "slot-records")]
    /// Per slot, whether its cell is live by this build's own walk.
    pub(in crate::build) fn live_slots(&self, x: &Expanded<'_>) -> Vec<bool> {
        let n = x.sources.len();
        let mut live = vec![false; n];
        self.walk_live(x, self.live_roots(x), &mut live, |_| true);
        SlotId::below(n)
            .map(|s| live[self.cell_of(s).index()])
            .collect()
    }

    /// Per slot, whether the ports' attributes make its cell live: a cell
    /// with a template slot whose port is live. A cell with no template
    /// slot, or that no template slot defines, is live when a root or a live
    /// cell needs it. A cell a template slot defines, whose ports are not
    /// live, stays dead whatever needs it.
    pub(in crate::build) fn live_by_attributes(&self, x: &Expanded<'_>) -> Vec<bool> {
        let n = x.sources.len();
        let (mut live, mut named) = (vec![false; n], vec![false; n]);
        for s in SlotId::below(n) {
            if let Some((t, ts)) = x.slots().template_slot(s) {
                let cell = self.cell_of(s);
                // What a component the build makes holds (a collect's math of a
                // number, VALUES-1.8) is live where a live cell needs it: the
                // template graph has it so, whatever else aliases it.
                if x.slots().template_slot(self.def(cell)).is_some() {
                    named[cell.index()] = true;
                }
                if x.compiled.plans.port_attrs(t, ts).has(PortAttrs::LIVE) {
                    live[cell.index()] = true;
                }
            }
        }
        // The elided slot is named: it stays dead whatever reads it, so
        // emit refuses a live reader of it (ADR 0123).
        if let Some(e) = x.elided {
            named[self.cell_of(e).index()] = true;
        }
        let mut stack = self.live_roots(x);
        stack.extend(SlotId::below(n).filter(|&c| live[c.index()] && self.def(c) == c));
        // The missing value (a reference whose referent this build does
        // not have) is a constant every reader may share, a named slot
        // among them (a copy's flags read from a referent not built yet):
        // it is live wherever it is read.
        let missing = x.missing.map(|s| self.cell_of(s));
        self.walk_live(x, stack, &mut live, |cell| {
            !named[cell.index()] || Some(cell) == missing
        });
        SlotId::below(n)
            .map(|s| live[self.cell_of(s).index()])
            .collect()
    }

    /// The cells the walk starts from: those of the roots' slots.
    fn live_roots(&self, x: &Expanded<'_>) -> Vec<SlotId> {
        let mut stack: Vec<SlotId> = Vec::new();
        let (rendered, in_sticky, as_value) = x.components.placement(x.root);
        // The hides of the entries of an ordered list, where one shows
        // elsewhere (`Stamp::view_reads_hides`).
        let shown = [&x.components.hidden_with, &x.components.entry_of];
        #[allow(clippy::iter_over_hash_type, reason = "roots of a walk, a set")]
        for &(c, _) in shown.into_iter().flat_map(|m| m.values()) {
            let (shape, np) = (x.components.shape(c), x.slots().n_public(c));
            for pi in shape.hide_slots(np).chain(shape.own_hide_slots(np)) {
                stack.push(self.cell_of(x.slots().slot(c, pi)));
            }
        }
        // The hides of what gives a list of values its entries, which the
        // view reads (`Stamp::view_reads_givers`).
        let mut givers: Vec<CompIdx> = x.components.givers().collect();
        let mut seen = crate::fx::HashSet::default();
        while let Some(c) = givers.pop() {
            if !seen.insert(c) {
                continue;
            }
            // A constant one, a copy's of its source's too, is read from
            // what is written.
            let hide = x.components.component_type[c.index()].prop_index("hide");
            let hide = hide.map(|pi| x.slots().slot(c, pi)).filter(|s| {
                s.index() < x.sources.len()
                    && !matches!(
                        x.sources[self.def(self.cell_of(*s)).index()],
                        BuiltSource::Const(_)
                    )
            });
            stack.extend(hide.map(|s| self.cell_of(s)));
            let ty = x.components.component_type[c.index()];
            // A collect's hide is its copies' too.
            let p = x.components.parent[c.index()];
            if !p.is_none()
                && let ty = x.components.component_type[p.index()]
                && ty.def().machinery == Some(crate::components::Machinery::Collect)
                && let Some(pi) = ty.prop_index("hide")
            {
                stack.push(self.cell_of(x.slots().slot(p, pi)));
            }
            // Whether a case is shown, so what it holds gives the entry.
            let active = ty.gate_prop().map(|pi| x.slots().slot(c, pi));
            stack.extend(active.map(|s| self.cell_of(s)));
            // An extend of one is one too (#4680).
            let list_input = ty.tag() == "mathInput"
                && std::iter::successors(Some(c), |&r| x.components.referent(r))
                    .find_map(|r| x.compiled.dast.says_list(x.components.dast_node[r.index()]))
                    == Some(true);
            if list_input && let Some(pi) = ty.prop_index("numItems") {
                stack.push(self.cell_of(x.slots().slot(c, pi)));
            }
            givers.extend(x.components.held(c));
            givers.extend(x.components.referent(c));
        }
        // The style overrides written as a reference
        // (`Stamp::view_reads_style_overrides`).
        let overrides = &x.compiled.plans.style_overrides;
        if !overrides.is_empty() {
            for c in CompIdx::below(x.components.dast_node.len()) {
                let node = x.components.dast_node[c.index()];
                let ports = overrides.get(&node).into_iter().flatten();
                let own = ports.filter_map(|(_, port)| x.slots().hidden_slot(c, port.index()));
                stack.extend(own.map(|s| self.cell_of(s)));
            }
        }
        // What decides which components a collect gathers, read once it is
        // built (`Built::structure_settled`).
        for g in &x.gates {
            let active = x.components.component_type[g.case.index()].gate_prop();
            stack.extend(active.map(|pi| self.cell_of(x.slots().slot(g.case, pi))));
        }
        stack.extend(x.present.iter().map(|&(s, ..)| self.cell_of(s)));
        stack.extend(x.weights.iter().map(|&(s, ..)| self.cell_of(s)));
        for l in &x.lengths {
            stack.push(self.cell_of(x.slots().slot(l.list, l.prop)));
        }
        // The index of a link through a list entry, read when an event
        // comes (#5801).
        for (.., cells, _) in &x.link_chosen_slots {
            stack.extend(cells.iter().map(|&(s, _)| self.cell_of(s)));
        }
        // The display settings a stand-in chooses among its members', where
        // one writes them: the view reads them through a copy of it
        // (`Document::settings_chain`), as `define`'s walk has it.
        #[allow(clippy::iter_over_hash_type, reason = "roots of a walk, a set")]
        for &w in x.stand_ins.keys() {
            let (ty, np) = (
                x.components.component_type[w.index()],
                x.slots().n_public(w),
            );
            for pi in crate::document::DISPLAY_SETTINGS
                .iter()
                .filter_map(|name| ty.prop_index(name))
                .filter(|&pi| pi < np)
            {
                let cell = self.cell_of(x.slots().slot(w, pi));
                if self.chooses_a_written(x, cell, 16) {
                    stack.push(cell);
                }
            }
        }
        let echoes = &x.compiled.plans.echoes;
        for c in CompIdx::below(x.components.component_type.len()) {
            let ty = x.components.component_type[c.index()];
            let np = x.slots().n_public(c);
            // The echoes whose attribute the document writes with a
            // reference (`Stamp::view_reads_echoes`).
            if !echoes.is_empty() {
                let node = x.components.dast_node[c.index()];
                stack.extend(
                    crate::components::derived::echoes_of(ty)
                        .filter(|(_, row)| x.compiled.plans.gives_setting(row.name))
                        .filter_map(|(op, _)| echoes.get(&(node, op)))
                        .map(|port| self.cell_of(x.slots().slot(c, port.index()))),
                );
            }
            if !echoes.is_empty() {
                let node = x.components.dast_node[c.index()];
                stack.extend(ty.echoed_settings().filter_map(|op| {
                    let slot = x.slots().slot(c, echoes.get(&(node, op))?.index());
                    (!matches!(x.sources[slot.index()], BuiltSource::Const(_)))
                        .then(|| self.cell_of(slot))
                }));
            }
            // Snapping reads a sticky group's settings and every point of
            // its members (`document/sticky.rs`); a member is rendered, so
            // in a sticky group is in a rendered one.
            let sticky =
                ty.is_sticky_group() || (in_sticky[c.index()] && ty.sticky_layout().is_some());
            // What the view reads only where it is given (`define`'s walk).
            let given = |pi: usize| {
                (rendered[c.index()] || as_value[c.index()])
                    && (ty.echoes_setting(pi, &x.compiled.plans.given_settings)
                        || ty.sent_if_given(pi).is_some_and(|when| {
                            let slot = self.cell_of(x.slots().slot(c, pi));
                            let def = self.def(slot).index();
                            def < x.sources.len()
                                && when.is_output(match &x.sources[def] {
                                    BuiltSource::Const(v) => Some(*v),
                                    _ => None,
                                })
                        }))
            };
            for pi in 0..np {
                if sticky
                    || ty.is_root_prop(np, pi)
                    || given(pi)
                    || (rendered[c.index()] && ty.is_rendered_prop(np, pi))
                    || (as_value[c.index()] && ty.is_value_prop(pi))
                {
                    stack.push(self.cell_of(x.slots().slot(c, pi)));
                }
            }
        }
        stack
    }

    /// Whether `cell` chooses among values one of which is given: any but
    /// the constant a setting nobody writes is, through a choose of
    /// another's.
    fn chooses_a_written(&self, x: &Expanded<'_>, cell: SlotId, depth: u32) -> bool {
        let BuiltSource::Op(op, start, _) = &x.sources[self.def(cell).index()] else {
            return false;
        };
        let PlannedOp::Spec(OpSpec::Vec(VecOp::Choose { n })) = **op else {
            return false;
        };
        x.op_inputs[start.index() + 1..][..usize::from(n)]
            .iter()
            .map(|&s| self.cell_of(s))
            .any(|s| match &x.sources[self.def(s).index()] {
                BuiltSource::Const(v) => !v.is_nan(),
                BuiltSource::Op(op, ..)
                    if depth > 0
                        && matches!(**op, PlannedOp::Spec(OpSpec::Vec(VecOp::Choose { .. }))) =>
                {
                    self.chooses_a_written(x, s, depth - 1)
                }
                _ => true,
            })
    }

    /// Mark live, in `live` by cell, every cell reached from `stack`
    /// through what it needs, where `may_mark` allows it; a cell it does not
    /// allow is neither marked nor followed.
    fn walk_live(
        &self,
        x: &Expanded<'_>,
        stack: Vec<SlotId>,
        live: &mut [bool],
        may_mark: impl Fn(SlotId) -> bool,
    ) {
        let seeds: Vec<(SlotId, BuiltSource)> = x
            .seeds
            .iter()
            .map(|&(s, from)| (s, BuiltSource::Alias(from)))
            .collect();
        self.walk_cells(
            x,
            stack,
            &seeds,
            |root| {
                if !live[root.index()] {
                    if !may_mark(root) {
                        return false;
                    }
                    live[root.index()] = true;
                }
                true
            },
            |def, stack| stack.extend(def.needs().map(|i| self.cell_of(i))),
        );
    }
}
