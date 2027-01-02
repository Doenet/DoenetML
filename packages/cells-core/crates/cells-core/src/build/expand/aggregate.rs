//! Aggregates: the ports whose plan is an operator over a collection of
//! components around the element, materialized from the tree the build
//! stamped: a collect's gathered children and their count, every matrix
//! input's grid, and the credit, steps and numbers, whose walks the
//! template graph shares ([`crate::aggregate`], which says what each is).
//!
//! A collection that crosses a repeat makes the aggregate a *counted
//! value*.

use super::*;

use crate::aggregate::{AggregateTree, COUNTED_TUPLE, Counter, Fill, rigid_opts, rigid_vertex};
use crate::components::containers::section::{FULL_NUMBER, join_with};
use crate::components::types::Wanted;
use crate::components::{AggOp, Aggregate, ArgFrom, Collection, PropFrom, Scored};
use crate::program::SymKind;
use crate::program::texts::Sep;

/// Expand, aggregates: a collect's gathered children and count, credit and
/// section numbers, materialized from the tree the build stamped.
impl<'c> Builder<'c> {
    /// Materialize the document's and every section's `creditAchieved`
    /// and `percentCreditAchieved`, and every section's `number`: the
    /// aggregates over the scored items and the sibling sections. Runs
    /// after every other prop has its source.
    pub(in crate::build) fn aggregate_sources(&mut self) -> Result<()> {
        let root = self.root;
        self.components.unscored = CompIdx::below(self.components.len())
            .filter(|&c| self.is_unscored(c))
            .collect();
        let stepped = self.stepped();
        // A root boxed for an error of its own holds no credit.
        if self.components.component_type[root.index()]
            .aggregate_prop(AggOp::Credit, Collection::ScoredItems)
            .is_some()
        {
            self.credit(root);
        }
        for c in CompIdx::below(self.components.len()) {
            // A copy (a collect's) aliases its referent's credit.
            if self.comp_instance[c.index()].is_none() {
                continue;
            }
            let ty = self.components.component_type[c.index()];
            // A document in the document holds the credit of what is in it,
            // which counts in the one around it on its own (#5574).
            if c != root && ty.plays(Role::Root) {
                self.credit(c);
            }
            if let Some(Scored::Aggregates { .. }) = ty.scored() {
                if self.aggregates_scores(c).ever() {
                    self.credit(c);
                } else {
                    self.untracked_credit(c);
                }
            }
        }
        for (c, steps) in stepped {
            if self.comp_instance[c.index()].is_none() {
                continue;
            }
            self.credit(c);
            self.completed(c, &steps);
        }
        // Whether what each container holds was just submitted, and the
        // credit its section-wide check work reports (ADR 0097).
        for c in CompIdx::below(self.components.len()) {
            if self.comp_instance[c.index()].is_none() {
                continue;
            }
            self.just_submitted(c);
        }
        self.check_work_credits(root);
        self.number_all(root);
        self.recompute_numbered_copies();
        self.num_columns_all();
        self.grid_sources()?;
        self.rigid_shapes()?;
        self.value_lists();
        self.point_measures();
        self.spreadsheet_sources();
        Ok(())
    }

    /// Place every spreadsheet's cells (ADR 0134): how far they reach, a
    /// counted value, and each place of its grid's text, the text of the
    /// cell placed there, else what a reader typed there.
    fn spreadsheet_sources(&mut self) {
        use crate::components::containers::spreadsheet::placement::{self, Sheet};
        for c in CompIdx::below(self.components.len()) {
            if self.comp_instance[c.index()].is_none() {
                continue;
            }
            let Some(sheet) = Sheet::of(self.components.component_type[c.index()]) else {
                continue;
            };
            let placed = placement::place(&*self, c);
            // The cells a whole row or column an index names made
            // (`$s.rows[$n]`, #3367) are there only while the index names
            // one: the grid reaches as far as the rest, and they, while
            // there.
            let going: Vec<((i64, i64), CompIdx)> = placed
                .at
                .iter()
                .filter(|&(_, &cell)| self.made_by_index(cell, sheet.cell_text))
                .map(|(&at, &cell)| (at, cell))
                .collect();
            let scope = self.components.scope[c.index()];
            for (axis, at, n) in [
                (0, sheet.rows_at, placed.rows),
                (1, sheet.cols_at, placed.cols),
            ] {
                let s = self.slot(c, at);
                let source = if going.is_empty() {
                    self.counted(s, n as f64)
                } else {
                    let rest = placed
                        .at
                        .iter()
                        .filter(|(_, cell)| !going.iter().any(|(_, g)| g == *cell))
                        .map(|(&(r, k), _)| if axis == 0 { r } else { k } + 1)
                        .max()
                        .unwrap_or(0);
                    let mut far = self.const_slot(rest as f64);
                    let none = self.const_slot(0.0);
                    for &((r, k), cell) in &going {
                        let text = self.slot(cell, sheet.cell_text);
                        let reach = self.const_slot((if axis == 0 { r } else { k } + 1) as f64);
                        let there = self.op_slot(OpSpec::BlankWith, &[text, reach], scope);
                        let reach = self.op_slot(OpSpec::BlankTo, &[there, none], scope);
                        far = self.op_slot(OpSpec::Max, &[far, reach], scope);
                    }
                    BuiltSource::Alias(far)
                };
                let op = if axis == 0 {
                    AggOp::PlacedRows
                } else {
                    AggOp::PlacedColumns
                };
                self.fill_aggregate(s, op, source);
            }
            let grids: Vec<CompIdx> = self
                .child_comps(c)
                .into_iter()
                .filter(|&k| self.components.component_type[k.index()] == sheet.grid)
                .collect();
            // An extend that writes rows of its own shares the source's cells,
            // whose formulas the source computes (#4026).
            let shared = self.source_places(c, &placed, &sheet);
            for grid in grids {
                for (i, row) in self.child_comps(grid).into_iter().enumerate() {
                    for (j, p) in self.child_comps(row).into_iter().enumerate() {
                        if self.components.component_type[p.index()] != sheet.place {
                            continue;
                        }
                        let source = match placed.at.get(&(i as i64, j as i64)) {
                            // A cell that extends through an index a value
                            // gives, while it names nothing: the place as
                            // if no cell were there (#3367).
                            Some(&cell) if self.extends_by_index(cell, sheet.cell_text) => {
                                let text = self.slot(cell, sheet.cell_text);
                                let typed = self.slot(p, sheet.place_typed);
                                self.op_source(OpSpec::BlankTo, &[text, typed])
                            }
                            Some(&cell) => BuiltSource::Alias(self.slot(cell, sheet.cell_text)),
                            None => BuiltSource::Alias(self.slot(p, sheet.place_typed)),
                        };
                        let s = self.slot(p, sheet.place_text);
                        self.fill_aggregate(s, AggOp::PlaceText, source);
                        let seen = match shared.get(&(i as i64, j as i64)) {
                            Some(&of) => {
                                self.components.shared_places.insert(p);
                                self.slot(of, sheet.place_evaluated)
                            }
                            None => s,
                        };
                        let s = self.slot(p, sheet.place_sheet_text);
                        if self.is_aggregate(s, AggOp::PlaceText) {
                            self.fill_aggregate(s, AggOp::PlaceText, BuiltSource::Alias(seen));
                        }
                    }
                }
            }
        }
    }

    /// The places of the grid of the spreadsheet that `c` extends, by row
    /// and column, where a cell of it that `c` shares is placed in both;
    /// none for any other spreadsheet.
    fn source_places(
        &self,
        c: CompIdx,
        placed: &crate::components::containers::spreadsheet::placement::Placed<CompIdx>,
        sheet: &crate::components::containers::spreadsheet::placement::Sheet,
    ) -> HashMap<(i64, i64), CompIdx> {
        let mut out = HashMap::default();
        let mut of = self.components.referent(c);
        let found = loop {
            let Some(source) = of else { return out };
            let has = self
                .child_comps(source)
                .into_iter()
                .find(|&k| self.components.component_type[k.index()] == sheet.grid);
            if let Some(grid) = has {
                break (source, grid);
            }
            of = self.components.referent(source);
        };
        let theirs = crate::components::containers::spreadsheet::placement::place(self, found.0);
        for (i, row) in self.child_comps(found.1).into_iter().enumerate() {
            for (j, p) in self.child_comps(row).into_iter().enumerate() {
                let at = (i as i64, j as i64);
                let (Some(&mine), Some(&cell)) = (placed.at.get(&at), theirs.at.get(&at)) else {
                    continue;
                };
                // A copy's cell holds a text of its own.
                let text = |c| self.source_past_aliases(self.slot(c, sheet.cell_text)).0;
                if text(mine) == text(cell) {
                    out.insert(at, p);
                }
            }
        }
        out
    }

    /// Whether cell `c` extends a place through an index a value gives
    /// (`<cell extend="$s.cells[$n][2]"/>`): it names nothing while the
    /// index is past the end.
    fn extends_by_index(&self, c: CompIdx, text: usize) -> bool {
        let i = self.comp_instance[c.index()];
        if i.is_none() {
            return false;
        }
        let inst = self.instances[i.index()];
        let plans = self.compiled.plans;
        let plan = plans.templates[inst.template.index()].plan(inst.elem);
        matches!(
            plan.props.get(text),
            Some(Source::Flow(Flow::Alias(Arg::Ref(p, _))))
                if plans.refs[p.index()]
                    .steps
                    .iter()
                    .any(|s| matches!(s, Step::Iter(ix) if ix.constant_value().is_none()))
        )
    }

    /// Whether cell `c` is one a whole row or column an index names made
    /// (`$s.rows[$n]`, #3367): no DoenetML of its own, and extending
    /// through that index.
    fn made_by_index(&self, c: CompIdx, text: usize) -> bool {
        let i = self.comp_instance[c.index()];
        !i.is_none() && {
            let inst = self.instances[i.index()];
            self.compiled.plans.templates[inst.template.index()]
                .row(inst.elem)
                .node
                == NodeId::NONE
                && self.extends_by_index(c, text)
        }
    }

    /// Materialize every list of its iterations' values
    /// ([`AggOp::Values`] over [`Collection::Iterations`]): the list of
    /// each iteration's item's default prop, after the element's own port
    /// `first` when there is one; the missing value past the most inputs
    /// an instruction reads.
    fn value_lists(&mut self) {
        for c in CompIdx::below(self.components.len()) {
            let i = self.comp_instance[c.index()];
            if i.is_none() {
                continue;
            }
            let inst = self.instances[i.index()];
            let plans = self.compiled.plans;
            // Each a list of values, or of products where each iteration
            // holds several (ADR 0136).
            let lists: Vec<(usize, Option<u8>, Collection, bool)> = plans.templates
                [inst.template.index()]
            .plan(inst.elem)
            .props
            .iter()
            .enumerate()
            .filter_map(|(pi, p)| match p {
                Source::Flow(Flow::Aggregate(Aggregate {
                    op: AggOp::Values { first },
                    over: over @ (Collection::Iterations | Collection::Gathered),
                })) => Some((pi, *first, *over, false)),
                Source::Flow(Flow::Aggregate(Aggregate {
                    op: AggOp::Products,
                    over: over @ Collection::Iterations,
                })) => Some((pi, None, *over, true)),
                _ => None,
            })
            .collect();
            // The components an iteration holds: its template's.
            let per = match plans.templates[inst.template.index()].row(inst.elem).body {
                Body::Repeat { template } => {
                    let held = &plans.templates[template.index()];
                    let shown =
                        |c: &&Child| !matches!(c, Child::Text(_)) && !plans.uncounted(template, c);
                    held.children.iter().filter(shown).count()
                }
                _ => 1,
            };
            for (pi, first, over, products) in lists {
                // (expression, value) pairs (`SymKind::ListOfMath`).
                let mut inputs: Vec<SlotId> = first
                    .map(|f| self.slot(c, usize::from(f)))
                    .into_iter()
                    .flat_map(|s| [s, s])
                    .collect();
                let items = self.iterated(c);
                // Where a conditional among them may show nothing, each
                // after whether it is there (#5955).
                let gated = !products && items.iter().any(|&k| self.shown_gate(k).is_some());
                if gated {
                    let first: Vec<SlotId> = std::mem::take(&mut inputs);
                    if let [s, ..] = first[..] {
                        inputs = vec![self.const_slot(1.0), s, s];
                    }
                }
                for item in items {
                    if gated {
                        let shown = self.shown_gate(item);
                        let shown = shown.unwrap_or_else(|| self.const_slot(1.0));
                        inputs.push(shown);
                    }
                    // A conditional, as the case it shows (#3822).
                    let item = self.case_stand_in(item).unwrap_or(item);
                    // A collect's copy reads its original's slots; an
                    // iteration's extend its own, which alias them, as the
                    // template graph has it; so does a math made of a number
                    // it gathers (VALUES-1.8).
                    let types = &self.components.component_type;
                    let item = match self.components.referent[item.index()] {
                        r if r != CompIdx::NONE
                            && over == Collection::Gathered
                            && types[r.index()] == types[item.index()] =>
                        {
                            r
                        }
                        _ => item,
                    };
                    let ty = self.components.component_type[item.index()];
                    // The expression its value stands for, a math's handle,
                    // and the value, a lowered math's or a number's number.
                    let coords = ty
                        .lists_as_coords()
                        .then(|| ty.default_sel())
                        .flatten()
                        .and_then(|sel| self.sel_slots(item, sel));
                    let counted = coords.is_some().then(|| ty.counted_coords()).flatten();
                    let pair =
                        match (coords, ty.math_list_ports()) {
                            // As many of them as it has (#2989).
                            (Some(_), _) if let Some(ports) = counted => {
                                let xs: Vec<SlotId> =
                                    ports.into_iter().map(|p| self.slot(item, p)).collect();
                                let scope = self.components.scope[item.index()];
                                let tuple = self.op_slot(COUNTED_TUPLE, &xs, scope);
                                self.typed_slots
                                    .push((tuple, crate::program::ValueType::Math));
                                (tuple, self.missing_slot())
                            }
                            // A point's or a vector's coordinates: the tuple
                            // of them, one alone its number.
                            (Some(xs), _) => match xs[..] {
                                [one] => (self.missing_slot(), one),
                                _ => {
                                    let n = crate::limits::byte(xs.len());
                                    let scope = self.components.scope[item.index()];
                                    let tuple = self.op_slot(
                                        OpSpec::Sym(SymKind::Tuple { n, kinds: 0 }),
                                        &xs,
                                        scope,
                                    );
                                    self.typed_slots
                                        .push((tuple, crate::program::ValueType::Math));
                                    (tuple, self.missing_slot())
                                }
                            },
                            (None, Some((expr, value))) => (
                                match expr {
                                    Some(x) => self.slot(item, x),
                                    None => self.missing_slot(),
                                },
                                self.slot(item, value),
                            ),
                            // A value the element types (`$v` in a repeat, a
                            // math or a number): as the build typed its cell.
                            (None, None) => match ty
                                .value_typed_by_element()
                                .then(|| ty.default_prop().and_then(|p| ty.prop_index(p)))
                                .flatten()
                            {
                                Some(value) => {
                                    let s = self.slot(item, value);
                                    // A math's handle where the cell is typed
                                    // math, as an alias of a math cell is
                                    // (`$v.value` of an input, #3868); a
                                    // number where it is a number.
                                    if self.typed_slots.iter().any(|&(t, k)| {
                                        t == s && k == crate::program::ValueType::Math
                                    }) || self.value_type(s) == crate::program::ValueType::Math
                                    {
                                        (s, s)
                                    } else if self.typed_slots.iter().any(|&(t, _)| t == s) {
                                        (self.missing_slot(), self.missing_slot())
                                    } else {
                                        (self.missing_slot(), s)
                                    }
                                }
                                None => (self.missing_slot(), self.missing_slot()),
                            },
                        };
                    inputs.extend([pair.0, pair.1]);
                }
                let s = self.slot(c, pi);
                let (kind, unit) = if products {
                    let per = crate::limits::byte(per);
                    (SymKind::ListOfProducts { per }, 2 * usize::from(per).max(1))
                } else if gated {
                    (SymKind::ListOfShown, 3)
                } else {
                    (SymKind::ListOfMath, 2)
                };
                // More items than one instruction reads: lists of them,
                // joined.
                let most = u8::MAX as usize;
                let chunk = most / unit * unit;
                let source = if inputs.len() <= most {
                    self.op_source(OpSpec::Sym(kind), &inputs)
                } else if chunk == 0 {
                    BuiltSource::Const(f64::NAN)
                } else {
                    let list_slot = |b: &mut Self, spec: SymKind, from: &[SlotId]| {
                        let list = b.op_slot(OpSpec::Sym(spec), from, inst.scope);
                        b.derived.insert(list, crate::program::ValueType::Math);
                        b.typed_slots.push((list, crate::program::ValueType::Math));
                        list
                    };
                    let join = |n: usize| SymKind::ListJoin {
                        n: crate::limits::byte(n),
                        lists: u64::MAX,
                        kinds: 0,
                        writes: false,
                    };
                    let mut lists: Vec<SlotId> = Vec::new();
                    for some in inputs.chunks(chunk) {
                        lists.push(list_slot(self, kind, some));
                    }
                    // A join marks up to 64 lists: more are joined in turn.
                    while lists.len() > 64 {
                        let mut joined = Vec::new();
                        for some in lists.chunks(64) {
                            joined.push(list_slot(self, join(some.len()), some));
                        }
                        lists = joined;
                    }
                    self.op_source(OpSpec::Sym(join(lists.len())), &lists)
                };
                let op = if products {
                    AggOp::Products
                } else {
                    AggOp::Values { first }
                };
                self.fill_aggregate(s, op, source);
            }
        }
    }

    /// Materialize each rigid shape over its iterations' points
    /// ([`AggOp::Rigid`]): the instruction a rigid polygon of as many
    /// points written out has, its outputs the points of its iterations.
    /// One of more points than an instruction takes is refused.
    fn rigid_shapes(&mut self) -> Result<()> {
        for c in CompIdx::below(self.components.len()) {
            let i = self.comp_instance[c.index()];
            if i.is_none() {
                continue;
            }
            let inst = self.instances[i.index()];
            let templates = &self.compiled.plans.templates;
            let props = &templates[inst.template.index()].plan(inst.elem).props;
            let Some((at, opts)) = props.iter().enumerate().find_map(rigid_opts) else {
                continue;
            };
            let mut vertices: Vec<(SlotId, AggOp)> = Vec::new();
            let mut given = Vec::new();
            for item in self.shown_child_comps(c) {
                let i = self.comp_instance[item.index()];
                if i.is_none() {
                    continue;
                }
                let own = self.instances[i.index()];
                let props = &templates[own.template.index()].plan(own.elem).props;
                for (pi, p) in props.iter().enumerate() {
                    if let Some(of) = rigid_vertex(p) {
                        let op = AggOp::RigidVertex {
                            given: crate::limits::two_bytes(of),
                        };
                        vertices.push((self.slot(item, pi), op));
                        given.push(self.slot(item, of));
                    }
                }
            }
            let n = vertices.len() / 2;
            if n > crate::limits::MAX_RIGID_VERTICES {
                self.fail_at_written(c);
                return Err(Error::TooLarge(format!(
                    "a rigid polygon with more than {} vertices",
                    crate::limits::MAX_RIGID_VERTICES
                )));
            }
            let head = self.slot(c, at);
            if n == 0 {
                self.fill_aggregate(head, AggOp::Rigid(opts), BuiltSource::Const(f64::NAN));
                continue;
            }
            given.extend((1..=3 + usize::from(opts.counted)).map(|k| self.slot(c, at + k)));
            let n = crate::limits::byte(n);
            let shape = self.op_source(OpSpec::Vec(VecOp::Shape { n, opts }), &given);
            self.fill_aggregate(head, AggOp::Rigid(opts), shape);
            for (k, (s, op)) in vertices.into_iter().enumerate() {
                let source = match crate::limits::byte(k) {
                    0 => BuiltSource::Alias(head),
                    k => BuiltSource::VecOut(head, k),
                };
                self.fill_aggregate(s, op, source);
            }
        }
        Ok(())
    }

    /// Materialize what is measured of the points a component's iterations
    /// hold ([`AggOp::PointsMean`], [`AggOp::PointsMeasure`]): the
    /// instruction a shape of as many points written out has.
    fn point_measures(&mut self) {
        for c in CompIdx::below(self.components.len()) {
            let i = self.comp_instance[c.index()];
            if i.is_none() {
                continue;
            }
            let inst = self.instances[i.index()];
            let measures: Vec<(SlotId, AggOp)> = self.compiled.plans.templates
                [inst.template.index()]
            .plan(inst.elem)
            .props
            .iter()
            .enumerate()
            .filter_map(|(pi, p)| match p {
                Source::Flow(Flow::Aggregate(a)) if a.op.over_points(0).is_some() => {
                    Some((self.slot(c, pi), a.op))
                }
                _ => None,
            })
            // An elided port is never computed (ADR 0123).
            .filter(|&(s, _)| Some(s) != self.elided)
            .collect();
            if measures.is_empty() {
                continue;
            }
            let mut coords: Vec<SlotId> = Vec::new();
            let mut dims: Vec<SlotId> = Vec::new();
            for item in self.iterated(c) {
                let ty = self.components.component_type[item.index()];
                let xy = ty.default_sel().and_then(|sel| self.sel_slots(item, sel));
                coords.extend(xy.into_iter().flatten());
                if let Some(n) = ty.prop_index("numDimensions") {
                    dims.push(self.slot(item, n));
                }
            }
            // What is measured is in the plane: a blank while a point has
            // another number of coordinates (ADR 0137), as a polygon's.
            let in_plane = (!coords.is_empty()).then(|| {
                let most: Vec<SlotId> = dims
                    .chunks(crate::limits::MAX_VEC_IN)
                    .map(|part| {
                        let n = crate::limits::byte(part.len());
                        let op = crate::program::Reduction::Max;
                        self.op_slot(OpSpec::Vec(VecOp::Reduce { op, n }), part, inst.scope)
                    })
                    .collect();
                let most = most
                    .into_iter()
                    .reduce(|a, b| self.op_slot(OpSpec::Max, &[a, b], inst.scope))
                    .expect("a point: checked above");
                let two = self.const_slot(2.0);
                self.op_slot(OpSpec::Eq, &[most, two], inst.scope)
            });
            // More than one instruction reads: not measured.
            let too_many = coords.len() > usize::from(u16::MAX);
            let n = if too_many { 0 } else { coords.len() / 2 };
            let mut heads: Vec<(VecOp, [SlotId; 2])> = Vec::new();
            for (s, op) in measures {
                let Some((spec, k, none)) = op.over_points(n) else {
                    continue;
                };
                let source = if n == 0 {
                    BuiltSource::Const(if too_many { f64::NAN } else { none })
                } else {
                    let of = match heads.iter().find(|(s, _)| *s == spec) {
                        Some(&(_, of)) => of,
                        None => {
                            let head = self.op_slot(OpSpec::Vec(spec), &coords, inst.scope);
                            let other = self.anon_slot(BuiltSource::VecOut(head, 1), inst.scope);
                            heads.push((spec, [head, other]));
                            [head, other]
                        }
                    };
                    let of = of[usize::from(k)];
                    match in_plane {
                        Some(p) => self.op_source(OpSpec::Vec(VecOp::Choose { n: 1 }), &[p, of]),
                        None => BuiltSource::Alias(of),
                    }
                };
                self.fill_aggregate(s, op, source);
            }
        }
    }

    /// Materialize every matrix input's grid (ADR 0045): the matrix of
    /// its boxes' expressions, the item of each item of its iterations, by
    /// row, its size read from its own ports ([`SymKind::Grid`]). One of
    /// more boxes than that reads is refused: its value would be none.
    fn grid_sources(&mut self) -> Result<()> {
        for c in CompIdx::below(self.components.len()) {
            let i = self.comp_instance[c.index()];
            if i.is_none() {
                continue;
            }
            let inst = self.instances[i.index()];
            let plans = self.compiled.plans;
            let grids: Vec<(usize, u8, u8, bool)> = plans.templates[inst.template.index()]
                .plan(inst.elem)
                .props
                .iter()
                .enumerate()
                .filter_map(|(pi, p)| match p {
                    Source::Flow(Flow::Aggregate(Aggregate {
                        op:
                            AggOp::Grid {
                                rows,
                                cols,
                                immediate,
                            },
                        ..
                    })) => Some((pi, *rows, *cols, *immediate)),
                    _ => None,
                })
                .collect();
            // Its rows are its repeat's iterations and their boxes, as the
            // graph stamps them (`grid_box`): not its label, whose notation
            // has a default prop too (an `<m>`, #4267).
            let Body::Repeat { template: row_t } =
                plans.templates[inst.template.index()].row(inst.elem).body
            else {
                continue;
            };
            let in_template = |b: &Self, k: CompIdx, t: TemplateId| {
                let ki = b.comp_instance[k.index()];
                !ki.is_none() && b.instances[ki.index()].template == t
            };
            for (pi, rows, cols, immediate) in grids {
                let mut inputs = vec![
                    self.slot(c, usize::from(rows)),
                    self.slot(c, usize::from(cols)),
                ];
                for row in self.child_comps(c) {
                    if !in_template(self, row, row_t) {
                        continue;
                    }
                    for b in self.child_comps(row) {
                        let ty = self.components.component_type[b.index()];
                        if let Some(at) = ty.box_expr(immediate) {
                            inputs.push(self.slot(b, at));
                        }
                    }
                }
                let s = self.slot(c, pi);
                let boxes = inputs.len() - 2;
                if boxes > crate::limits::MAX_MATRIX_BOXES {
                    self.fail_at_written(c);
                    return Err(crate::limits::too_many_boxes(boxes));
                }
                let source = self.op_source(OpSpec::Sym(SymKind::Grid), &inputs);
                self.fill_aggregate(
                    s,
                    AggOp::Grid {
                        rows,
                        cols,
                        immediate,
                    },
                    source,
                );
            }
        }
        Ok(())
    }

    /// The components among `c`'s children.
    pub(in crate::build) fn child_comps(&self, c: CompIdx) -> Vec<CompIdx> {
        let (s, n) = (
            self.components.child_start[c.index()] as usize,
            self.components.child_count[c.index()] as usize,
        );
        self.components.child_list[s..s + n]
            .iter()
            .filter_map(|e| e.as_comp())
            .collect()
    }

    /// Whether component `c` isn't counted among those of the wrapper that
    /// holds it (LISTS-2.4), as `Plans::uncounted` has it.
    pub(in crate::build) fn uncounted(&self, c: CompIdx) -> bool {
        let uncounted = &self.compiled.plans.uncounted;
        self.components.component_type[c.index()].is_aside()
            || uncounted.contains(&self.components.dast_node[c.index()])
            // What a reference shows, made with that as its node.
            || (self.components.ref_node.get(&c)).is_some_and(|n| uncounted.contains(n))
    }

    /// The components among `c`'s children but those not counted among a
    /// wrapper's (LISTS-2.4), as the template graph has it.
    pub(in crate::build) fn shown_child_comps(&self, c: CompIdx) -> Vec<CompIdx> {
        let mut all = self.child_comps(c);
        all.retain(|&k| !self.uncounted(k));
        all
    }

    /// Those of [`Self::shown_child_comps`] a repeat-like component's
    /// iterations hold, as the template graph has them: not its own, a
    /// `<label>` written in it, which has a default prop too (#4852).
    fn iterated(&self, c: CompIdx) -> Vec<CompIdx> {
        let of = |k: CompIdx| {
            let i = self.comp_instance[k.index()];
            (!i.is_none()).then(|| self.instances[i.index()].template)
        };
        let own = of(c).filter(|&t| {
            let e = self.instances[self.comp_instance[c.index()].index()].elem;
            let row = self.compiled.plans.templates[t.index()].row(e);
            matches!(row.body, Body::Repeat { .. })
        });
        let mut all = self.shown_child_comps(c);
        if own.is_some() {
            all.retain(|&k| of(k) != own);
        }
        all
    }

    /// Expand a collect: its children are copies of what it
    /// gathers, and its count is how many.
    pub(in crate::build) fn expand_collect(&mut self, comp: CompIdx) -> Result<()> {
        let inst = self.instances[self.comp_instance[comp.index()].index()];
        let tpl = &self.compiled.plans.templates[inst.template.index()];
        let Body::Collect {
            component_type,
            numbers,
        } = tpl.row(inst.elem).body
        else {
            unreachable!()
        };
        let wanted = Wanted {
            ty: component_type,
            numbers,
        };
        let from = tpl
            .plan(inst.elem)
            .from
            .expect("planning gave a collect its `from`");
        let mut found = Vec::new();
        // From more than one, the containers of a name each in a case.
        for from in std::iter::once(from).chain(tpl.plan(inst.elem).more_from().iter().copied()) {
            let (target, _) = self.resolve(from, inst.scope)?;
            let mut from_here = Vec::new();
            match target {
                Resolved::Comp(c) => {
                    self.collect_descendants(c, wanted, &mut from_here)?;
                    // A container named in a case (`$cc.g`) is gathered from
                    // while the case is shown.
                    let through = self.compiled.plans.refs[from.index()]
                        .steps
                        .iter()
                        .any(|s| matches!(s, Step::InOption(_)));
                    let case = self.components.parent[c.index()];
                    if through && !from_here.is_empty() && case != CompIdx::NONE {
                        self.gather_in_case(case, 0, &mut from_here);
                    }
                }
                Resolved::Iter(repeat, s) => {
                    for c in self.iteration_components(repeat, s) {
                        if self.is_iteration_item(c) {
                            continue;
                        }
                        let ty = self.collected_as(c);
                        let indexed =
                            self.indexed.contains_key(&c) || self.indexed_placed.contains_key(&c);
                        if indexed || ty.gathered_by(component_type) {
                            self.descend(c, wanted, &mut from_here)?;
                        } else {
                            self.collect_descendants(c, wanted, &mut from_here)?;
                        }
                    }
                }
                Resolved::Missing => {}
                Resolved::Chosen { .. } => {
                    return Err(Error::Unsupported(
                        "<collect from> cannot be indexed by a cell".into(),
                    ));
                }
            }
            found.append(&mut from_here);
        }
        let ty = tpl.row(inst.elem).component_type;
        found.truncate(ty.gathered(&tpl.plan(inst.elem).props, found.len()));
        // A `maxNumber` that can change: at most what it holds when built,
        // and built again when it changes (#3832), as a list's live length
        // is (`Built::structure_settled`).
        if let Some(pi) = ty.prop_index("maxNumber")
            && !matches!(
                tpl.plan(inst.elem).props.get(pi),
                None | Some(Source::Leaf(Leaf::Const(_)))
            )
        {
            let key = (inst.scope, tpl.row(inst.elem).node);
            let gathered = self.counts.get(key.0, key.1);
            if !self.lengths.iter().any(|l| l.key == key) {
                self.lengths.push(Length {
                    list: comp,
                    prop: pi,
                    key,
                    gathered,
                });
            }
            found.truncate(gathered as usize);
        }
        let mut copies = Vec::with_capacity(found.len());
        for &c in &found {
            // Created without a type, the root standing in, so `copy_into`
            // allocates the slots once.
            let copy = self.new_component(
                Role::Root.ty(),
                StrId::NONE,
                comp,
                NodeId::NONE,
                inst.scope,
                0,
            );
            let found_type = self.collected_as(c);
            if found_type == component_type || found_type.built_on(component_type) {
                self.copy_into(copy, c);
                // One of a list has rows of its own over its entries.
                self.rows_of(copy, &[], &[]);
                self.sampled_copies.push((copy, c, comp));
            } else if component_type.wraps_gathered_text() {
                self.paragraph_of(copy, c, component_type, inst.scope);
            } else {
                self.value_of_row(copy, c, component_type);
            }
            self.collect_style(copy, c, comp, inst);
            self.collect_flags(copy, c, comp, inst);
            self.copy_children(copy, c, inst.scope);
            copies.push(copy);
        }
        let entries: Vec<ChildEntry> = copies.iter().map(|&c| ChildEntry::comp(c)).collect();
        self.set_children(comp, &entries);
        let ty = self.components.component_type[comp.index()];
        let count = ty
            .aggregate_prop(AggOp::Count, Collection::Gathered)
            .expect("a collect counts what it gathers");
        let s0 = self.slot(comp, count);
        // With no gathered original in an iteration, the number gathered is
        // a constant at every count. Otherwise it is a counted value, which
        // holds the number gathered (ADR 0028).
        let count = self.counted(s0, copies.len() as f64);
        if matches!(count, BuiltSource::Op(..)) {
            self.follows_counts.insert(comp);
        }
        self.fill_aggregate(s0, AggOp::Count, count);
        self.collected.insert(comp, copies);
        Ok(())
    }

    /// The graph `c` sits in, nearest above it, if any.
    fn graph_above(&self, c: CompIdx) -> Option<CompIdx> {
        let mut p = self.components.parent[c.index()];
        while p != CompIdx::NONE {
            if self.components.component_type[p.index()]
                .graph_bounds()
                .is_some()
            {
                return Some(p);
            }
            p = self.components.parent[p.index()];
        }
        None
    }

    /// The source of slot `s`, past aliases.
    fn source_past_aliases(&self, mut s: SlotId) -> (SlotId, &BuiltSource) {
        for _ in 0..64 {
            match &self.sources[s.index()] {
                BuiltSource::Alias(to) => s = *to,
                _ => break,
            }
        }
        (s, &self.sources[s.index()])
    }

    /// A curve `copy` of `original` gathered by `collect` into a graph
    /// `original` isn't in: sampled over that graph, cut to its domain, as
    /// one written there is, not over its original's graph, or [-10, 10]
    /// outside one (function.graph, #4910). Its `xmin`, `xmax` and
    /// `samples` are made again over the collect's graph; the rest stays
    /// its original's.
    pub(in crate::build) fn sampled_in_graph(
        &mut self,
        copy: CompIdx,
        original: CompIdx,
        collect: CompIdx,
    ) {
        let ty = self.components.component_type[copy.index()];
        let (Some(samples), Some(xmin), Some(xmax)) = (
            ty.prop_index("samples"),
            ty.prop_index("xmin"),
            ty.prop_index("xmax"),
        ) else {
            return;
        };
        let Some(graph) = self.graph_above(collect) else {
            return;
        };
        if self.graph_above(original) == Some(graph) {
            return;
        }
        let gty = self.components.component_type[graph.index()];
        let Some([gxmin, gxmax, _, _]) = gty.graph_bounds() else {
            return;
        };
        // Past each side by a tenth of its width, as its `curveXmin` and
        // `curveXmax` are, which have no cells where nothing written in it
        // reads them.
        let scope = self.components.scope[copy.index()];
        let (gxmin, gxmax) = (self.slot(graph, gxmin), self.slot(graph, gxmax));
        let width = self.op_slot(OpSpec::Sub, &[gxmax, gxmin], scope);
        let tenth = self.const_slot(0.1);
        let past = self.op_slot(OpSpec::Mul, &[width, tenth], scope);
        let gx0 = self.op_slot(OpSpec::Sub, &[gxmin, past], scope);
        let gx1 = self.op_slot(OpSpec::Add, &[gxmax, past], scope);
        // Its samples: an operator over its x-range, then the function.
        let (_, source) = self.source_past_aliases(self.slot(original, samples));
        let BuiltSource::Op(op, start, n) = source else {
            return;
        };
        let PlannedOp::Spec(spec @ OpSpec::Sym(SymKind::Sample | SymKind::SampleFunction)) = **op
        else {
            return;
        };
        let inputs: Vec<SlotId> =
            self.op_inputs[start.index()..start.index() + usize::from(*n)].to_vec();
        if inputs.len() < 2 {
            return;
        }
        // Its x-range: the graph's, or that cut to its domain.
        let range = match spec {
            OpSpec::Sym(SymKind::Sample) => Some((gx0, gx1)),
            _ => {
                // Its range's head, output 0, is its `xmin`: the domain
                // read with the graph's sides.
                let (_, x0) = self.source_past_aliases(inputs[0]);
                match x0 {
                    BuiltSource::Op(op, st, 4)
                        if matches!(**op, PlannedOp::Spec(OpSpec::Vec(VecOp::DomainRange))) =>
                    {
                        let d = &self.op_inputs[st.index()..st.index() + 4];
                        Some((op.clone(), [d[2], d[3]]))
                    }
                    _ => None,
                }
                .map(|(op, [d0, d1])| {
                    let src = self.planned_source(*op, &[gx0, gx1, d0, d1]);
                    let head = self.anon_slot(src, scope);
                    (head, self.anon_slot(BuiltSource::VecOut(head, 1), scope))
                })
            }
        };
        let Some((x0, x1)) = range else {
            return;
        };
        // `Sample` reads its expression first, `SampleFunction` its range.
        let mut new_inputs = inputs.clone();
        let at = usize::from(matches!(spec, OpSpec::Sym(SymKind::Sample)));
        if new_inputs.len() < at + 2 {
            return;
        }
        new_inputs[at] = x0;
        new_inputs[at + 1] = x1;
        let src = self.op_source(spec, &new_inputs);
        let s = self.slot(copy, samples);
        self.set_source(s, src);
        let s = self.slot(copy, xmin);
        self.set_source(s, BuiltSource::Alias(x0));
        let s = self.slot(copy, xmax);
        self.set_source(s, BuiltSource::Alias(x1));
    }

    /// Whether each item of `c` is a paragraph a collect of `wanted` gathers
    /// ([`ComponentType::writes_gathered_paragraphs`]), as the template
    /// graph asks.
    pub(in crate::build) fn writes_paragraphs(
        &mut self,
        c: CompIdx,
        wanted: ComponentType,
    ) -> bool {
        let ty = self.components.component_type[c.index()];
        if !ty.writes_gathered_paragraphs(wanted) {
            return false;
        }
        let unit = ty.prop_index("unit").expect("a lorem's unit");
        // As planned, its slots being wired later: a copy's is what it
        // copies has.
        let mut at = c;
        for _ in 0..64 {
            let inst = self.comp_instance[at.index()];
            match self.plan_props(at).and_then(|props| props.get(unit)) {
                Some(&Source::Leaf(Leaf::Const(v))) => {
                    return v == crate::program::lorem::Unit::Paragraph.code();
                }
                Some(&Source::Flow(Flow::Alias(Arg::Ref(p, _)))) => {
                    let scope = self.instances[inst.index()].scope;
                    let Ok((Resolved::Comp(of), _)) = self.resolve(p, scope) else {
                        return false;
                    };
                    at = of;
                }
                _ => match self.components.referent[at.index()] {
                    CompIdx::NONE => return false,
                    of => at = of,
                },
            }
        }
        false
    }

    /// Make `made`, what a collect of paragraphs gathers for `item`, one a
    /// `<lorem>` writes (#5507): a `<p>` (`ty`) holding a copy of it, as the
    /// template graph makes it.
    fn paragraph_of(&mut self, made: CompIdx, item: CompIdx, ty: ComponentType, scope: ScopeId) {
        let held = self.components.component_type[item.index()]
            .scalar_prop()
            .expect("a text");
        let held = self.slot(item, held);
        self.components.component_type[made.index()] = ty;
        self.components.referent[made.index()] = item;
        self.allocate_slots(made, ty.prop_defs().len());
        let missing = self.missing_slot();
        for pi in 0..ty.prop_defs().len() {
            let s = self.slot(made, pi);
            let text = Some(pi) == ty.prop_index("text");
            self.set_source(s, BuiltSource::Alias(if text { held } else { missing }));
        }
        let text = self.new_component(Role::Root.ty(), StrId::NONE, made, NodeId::NONE, scope, 0);
        self.copy_into(text, item);
        self.set_children(made, &[ChildEntry::comp(text)]);
    }

    /// The slot of the value component `c` holds: its expression, where it
    /// has one, else its number, text or boolean.
    pub(in crate::build) fn value_slot(&self, c: CompIdx) -> SlotId {
        let ty = self.components.component_type[c.index()];
        match ty.math_ports() {
            Some((expr, _)) if self.value_type(self.slot(c, expr)) == ValueType::Math => {
                self.slot(c, expr)
            }
            Some((_, value)) => self.slot(c, value),
            None => self.slot(c, ty.scalar_prop().expect("a value")),
        }
    }

    /// Make `made`, what a collect of values gathers for `row`, a value held
    /// otherwise: an entry of a list of maths (`collect.list-entries`,
    /// #3849), a number a collect of maths gathers, or what a tag computes
    /// (VALUES-1.8): a `ty`, a `<math>` say, of its value, hidden as it is,
    /// as the template graph makes it.
    fn value_of_row(&mut self, made: CompIdx, row: CompIdx, ty: ComponentType) {
        let row_type = self.components.component_type[row.index()];
        let held = match row_type.coords_positions() {
            // A point's coordinates (`$P.coords`): the tuple of them.
            Some((count, parts)) => {
                let kind = SymKind::live_coords(parts.len(), false);
                let inputs = std::iter::once(count).chain(parts);
                let inputs: Vec<SlotId> = inputs.map(|pi| self.slot(row, pi)).collect();
                let scope = self.components.scope[made.index()];
                let s = self.op_slot(OpSpec::Sym(kind), &inputs, scope);
                self.derived.insert(s, ValueType::Math);
                self.typed_slots.push((s, ValueType::Math));
                s
            }
            None => self.value_slot(row),
        };
        let list = self.components.parent[row.index()];
        let hide = (list != CompIdx::NONE)
            .then(|| {
                let shape = self.components.shape(list);
                shape.entry_row()?;
                let k = self.child_comps(list).iter().position(|&x| x == row)?;
                let at = shape.row_own_hide_slot(self.slots().n_public(list), k + 1)?;
                Some(self.slot(list, at))
            })
            .flatten();
        self.components.component_type[made.index()] = ty;
        self.components.referent[made.index()] = row;
        self.allocate_slots(made, ty.prop_defs().len());
        let math = ty.math_ports();
        let (expr, value) =
            math.unwrap_or_else(|| (usize::MAX, ty.scalar_prop().expect("a value")));
        let missing = self.missing_slot();
        let anchor = ty.anchor_props().unwrap_or([usize::MAX; 2]);
        if math.is_some() {
            self.typed_slots
                .push((self.slot(made, expr), ValueType::Math));
        }
        // What it writes of its own, an entry of a list of maths nothing.
        let own = row_type != Role::MathValue.ty();
        let n_row = self.slots().n_public(row);
        for pi in 0..ty.prop_defs().len() {
            let s = self.slot(made, pi);
            let source = if pi == expr {
                match self.value_type(held) {
                    ValueType::Math => BuiltSource::Alias(held),
                    _ => self.op_source(
                        OpSpec::Sym(SymKind::NumberAsMath {
                            writes: true,
                            // A coordinate that is no number is its math, and
                            // an area its `π`.
                            symbolic: true,
                        }),
                        &[held],
                    ),
                }
            } else if pi == value && math.is_none() {
                BuiltSource::Alias(held)
            } else if pi == value {
                let e = self.slot(made, expr);
                self.op_source(OpSpec::Sym(SymKind::Evaluate), &[e])
            } else if let PropFrom::Computed { op, args } = ty.prop_defs()[pi].from {
                let inputs: Vec<SlotId> = args
                    .iter()
                    .map(|a| match *a {
                        ArgFrom::Prop(p) => self.slot(made, usize::from(p)),
                        ArgFrom::Const(k) => self.const_slot(k.value()),
                    })
                    .collect();
                if let OpSpec::Sym(kind) = op
                    && let Some(held) = match kind {
                        k if k.makes_text() => Some(ValueType::Text),
                        k if k.makes_math() => Some(ValueType::Math),
                        _ => None,
                    }
                {
                    self.derived.insert(s, held);
                    self.typed_slots.push((s, held));
                }
                self.op_source(op, &inputs)
            } else if let Some(h) = hide.filter(|_| Some(pi) == ty.prop_index("hide")) {
                BuiltSource::Alias(h)
            } else if Some(pi) == ty.prop_index("written") {
                // It shows its `expr`.
                BuiltSource::Const(f64::NAN)
            } else if let Some(k) = anchor.iter().position(|&a| a == pi) {
                // Where it is drawn in a graph: where its value is, else
                // the origin, as a math written there with none is.
                // A math value's is none it was given (#4176), but where
                // the graph it is written in keeps one (#2934).
                match row_type.anchor_props().map(|at| self.slot(row, at[k])) {
                    Some(at)
                        if row_type != Role::MathValue.ty()
                            || matches!(
                                self.sources[at.index()],
                                BuiltSource::Op(..) | BuiltSource::VecOut(..)
                            ) =>
                    {
                        BuiltSource::Alias(at)
                    }
                    _ => BuiltSource::Const(0.0),
                }
            } else if let Some(at) =
                (row_type.prop_index(ty.prop_defs()[pi].name)).filter(|&at| own && at < n_row)
            {
                BuiltSource::Alias(self.slot(row, at))
            } else {
                BuiltSource::Alias(missing)
            };
            self.set_source(s, source);
        }
    }

    /// The style number of `copy`, what collect `collect` gathers of `of`,
    /// where `of` is given none: its list's, for an entry of one that
    /// writes one, else the collect's (LISTS-1.5, #5782). The template graph
    /// does the same.
    fn collect_style(&mut self, copy: CompIdx, of: CompIdx, collect: CompIdx, inst: Instance) {
        let ty = self.components.component_type[copy.index()];
        let Some(pi) = ty.style_prop() else {
            return;
        };
        let source = match self.style_giver(of) {
            Some(giver) if giver == of => return,
            Some(list) => self.components.component_type[list.index()]
                .style_prop()
                .and_then(|at| self.slot_or_const(list, at))
                .map(BuiltSource::Alias),
            None => {
                match (self.compiled.plans).collect_style_port(ty, (inst.template, inst.elem)) {
                    Some(at) => self.slot_or_const(collect, at).map(BuiltSource::Alias),
                    None => Some(BuiltSource::Const(1.0)),
                }
            }
        };
        if let Some(source) = source {
            let s = self.slot(copy, pi);
            self.set_source(s, source);
        }
    }

    /// What gives `c` a style before what it sits in does, as
    /// `Document::style_givers` finds it: `c` where it, or what it shows,
    /// writes a `styleNumber`; else, for an entry of a list, the list where
    /// that does; else none.
    pub(super) fn style_giver(&mut self, c: CompIdx) -> Option<CompIdx> {
        if self.gives_style(c) {
            return Some(c);
        }
        let list = self.components.parent[c.index()];
        (list != CompIdx::NONE
            && self.components.shape(list).entry_row().is_some()
            && self.gives_style(list))
        .then_some(list)
    }

    /// Whether `c`, or what it refers to or a row is made for, writes a
    /// `styleNumber`.
    fn gives_style(&mut self, c: CompIdx) -> bool {
        let mut at = c;
        for _ in 0..64 {
            let mut next = match self.components.referent[at.index()] {
                CompIdx::NONE => self.source_of_row(at),
                of => Some(of),
            };
            let i = self.comp_instance[at.index()];
            if !i.is_none() {
                let inst = self.instances[i.index()];
                let plans = &self.compiled.plans;
                if plans.writes_style(self.compiled.dast, inst.template, inst.elem) {
                    return true;
                }
                // One whose ports are not made yet.
                let extend = plans.templates[inst.template.index()]
                    .plan(inst.elem)
                    .extend;
                // What a collect gathers may not be known yet: the style
                // planned for the extend itself, as the graph.
                if extend.is_some_and(|p| plans.names_gathered(p)) {
                    return true;
                }
                if let (None, Some(p)) = (next, extend) {
                    let ty = self.components.component_type[at.index()];
                    next = self.extend_referent(p, inst.scope, ty).ok().flatten();
                }
            }
            match next {
                Some(of) if of != at => at = of,
                _ => return false,
            }
        }
        false
    }

    /// The collect's flags on its copy `copy` of `of`, where `of` writes
    /// none ([`Plans::collect_flags`], as the template graph asks): each is
    /// set while its source's or the collect's is, and holds the copy.
    fn collect_flags(&mut self, copy: CompIdx, of: CompIdx, collect: CompIdx, inst: Instance) {
        let i = self.comp_instance[of.index()];
        if i.is_none() {
            return;
        }
        let source = self.instances[i.index()];
        for flag in self.compiled.plans.collect_flags(
            self.compiled.dast,
            (source.template, source.elem),
            (inst.template, inst.elem),
            self.components.component_type[copy.index()],
        ) {
            let s = self.slot(copy, flag.port);
            let set = match flag.of {
                None => BuiltSource::Const(1.0),
                Some(at) => {
                    let (Some(own), Some(around)) = (
                        self.slot_or_const(of, flag.own),
                        self.slot_or_const(collect, at),
                    ) else {
                        continue;
                    };
                    self.op_source(OpSpec::Max, &[own, around])
                }
            };
            self.set_source(s, set);
            if let Some(spares) = flag.spares {
                self.entry_flags.push((copy, s, spares));
            }
        }
    }

    /// Give `copy`, a bare copy of collect `collect`, copies of what the
    /// collect gathered, as its children (CORE-REQUESTS row 97).
    pub(in crate::build) fn copy_gathered(
        &mut self,
        copy: CompIdx,
        collect: CompIdx,
        scope: ScopeId,
    ) {
        let gathered = self.collected.get(&collect).cloned().unwrap_or_default();
        let mut entries = Vec::with_capacity(gathered.len());
        for c in gathered {
            let made =
                self.new_component(Role::Root.ty(), StrId::NONE, copy, NodeId::NONE, scope, 0);
            self.copy_into(made, c);
            self.held_where_placed(made);
            self.rows_of(made, &[], &[]);
            self.copy_children(made, c, scope);
            entries.push(ChildEntry::comp(made));
        }
        self.set_children(copy, &entries);
    }

    /// Give `copy`, a copy a collect gathered of a container (a `<p>`),
    /// copies of `of`'s children in their places, as an extend's are: its
    /// text as written, each component a copy of its own. A value has none.
    fn copy_children(&mut self, copy: CompIdx, of: CompIdx, scope: ScopeId) {
        if !self.components.component_type[of.index()].container() {
            return;
        }
        let (s, n) = (
            self.components.child_start[of.index()] as usize,
            self.components.child_count[of.index()] as usize,
        );
        let kids: Vec<ChildEntry> = self.components.child_list[s..s + n].to_vec();
        let mut entries = Vec::with_capacity(kids.len());
        for k in kids {
            let Some(c) = k.as_comp() else {
                entries.push(k);
                continue;
            };
            let made =
                self.new_component(Role::Root.ty(), StrId::NONE, copy, NodeId::NONE, scope, 0);
            self.copy_into(made, c);
            self.held_where_placed(made);
            self.rows_of(made, &[], &[]);
            self.copy_children(made, c, scope);
            entries.push(ChildEntry::comp(made));
        }
        self.set_children(copy, &entries);
    }

    /// The slot holding prop `prop` of `c` as written: its original's, for a
    /// copy a collect makes.
    fn written_at(&self, c: CompIdx, prop: usize) -> SlotId {
        let mut s = self.slot(c, prop);
        if self.comp_instance[c.index()].is_none() {
            while let BuiltSource::Alias(of) = self.sources[s.index()] {
                s = of;
            }
        }
        s
    }

    /// What each collected section's original computes from its number (its
    /// `sectionNumber`, the title made of it), and a section in it from
    /// those, is computed again from the copy's own (#5890).
    fn recompute_numbered_copies(&mut self) {
        let copies = std::mem::take(&mut self.numbered_copies);
        for &c in &copies {
            let of = self.components.referent[c.index()];
            let Some(number) = self.components.component_type[c.index()]
                .aggregate_prop(AggOp::Count, Collection::SectionsThrough)
            else {
                continue;
            };
            // The numbers the copy has of its own, by its original's: its
            // number, and the full number of the copy it is in.
            let mut own: HashMap<SlotId, Option<SlotId>> = HashMap::default();
            own.insert(self.slot(of, number), Some(self.slot(c, number)));
            let (mut up, mut up_of) = (c, of);
            loop {
                up = self.components.parent[up.index()];
                up_of = self.components.parent[up_of.index()];
                if up == CompIdx::NONE
                    || up_of == CompIdx::NONE
                    || self.components.referent[up.index()] != up_of
                {
                    break;
                }
                let n = self.slots().n_public(up).min(self.slots().n_public(up_of));
                for pi in 0..n {
                    let (theirs, ours) = (self.slot(up_of, pi), self.slot(up, pi));
                    own.entry(theirs).or_insert(Some(ours));
                }
            }
            let scope = self.components.scope[c.index()];
            if let Some(full) = self.full_number(c, number)
                && let Some(pi) = self.components.component_type[c.index()].prop_index(FULL_NUMBER)
            {
                own.insert(self.slot(of, pi), Some(full));
                self.set_source(self.slot(c, pi), BuiltSource::Alias(full));
            }
            for pi in (0..self.slots().n_public(c)).filter(|&pi| pi != number) {
                let (ours, theirs) = (self.slot(c, pi), self.slot(of, pi));
                if !matches!(self.sources[ours.index()], BuiltSource::Alias(s) if s == theirs) {
                    continue;
                }
                if let Some(again) = self.computed_again(theirs, &mut own, scope) {
                    self.set_source(ours, BuiltSource::Alias(again));
                }
            }
        }
    }

    /// The full number of collected section `c`, whose own is prop `number`:
    /// after that of the numbered component it is placed in, as
    /// `Document::section_number` composes its heading's. None for a type
    /// that keeps none, or in one.
    fn full_number(&mut self, c: CompIdx, number: usize) -> Option<SlotId> {
        let ty = self.components.component_type[c.index()];
        let numbered = ty.def().numbered?;
        ty.prop_index(FULL_NUMBER)?;
        let scope = self.components.scope[c.index()];
        let n = self.slot(c, number);
        let join = |s: &mut Self, inputs: &[SlotId]| {
            let made = s.op_slot(join_with(inputs.len(), Sep::Dot), inputs, scope);
            s.typed_slots.push((made, ValueType::Text));
            made
        };
        let own = join(self, &[n]);
        let above = |s: &Self, hit: &dyn Fn(ComponentType) -> bool| {
            let mut up = s.components.parent[c.index()];
            while up != CompIdx::NONE && !hit(s.components.component_type[up.index()]) {
                up = s.components.parent[up.index()];
            }
            (up != CompIdx::NONE).then_some(up)
        };
        let Some(parent) = above(self, &|ty| ty.def().numbered.is_some()) else {
            return Some(own);
        };
        let lists = above(self, &|ty| !ty.passes_list_items()).is_some_and(|up| {
            (self.components.component_type[up.index()].def().numbered)
                .and_then(|n| n.as_list)
                .is_some_and(|p| AggregateTree::flag_on(self, up, p))
        });
        if lists
            || (numbered.list_item).is_some_and(|p| AggregateTree::flag_on(self, c, p))
            || AggregateTree::const_of(self, c, numbered.include_parent) == Some(0.0)
        {
            return Some(own);
        }
        let full = self.components.component_type[parent.index()].prop_index(FULL_NUMBER)?;
        let full = self.slot(parent, full);
        let with_parent = join(self, &[full, n]);
        if AggregateTree::const_of(self, c, numbered.include_parent).is_some() {
            return Some(with_parent);
        }
        // A value says whether it includes its parent's (#5348).
        let one = self.const_slot(1.0);
        let includes = self.slot(c, numbered.include_parent);
        let pick = self.op_slot(OpSpec::Add, &[includes, one], scope);
        let chosen = self.op_slot(
            OpSpec::Vec(VecOp::Choose { n: 2 }),
            &[pick, own, with_parent],
            scope,
        );
        self.typed_slots.push((chosen, ValueType::Text));
        Some(chosen)
    }

    /// Slot `s` computed again from the slots `own` has for some of what it
    /// is computed from; None for one computed from none of them.
    fn computed_again(
        &mut self,
        s: SlotId,
        own: &mut HashMap<SlotId, Option<SlotId>>,
        scope: ScopeId,
    ) -> Option<SlotId> {
        if let Some(&known) = own.get(&s) {
            return known;
        }
        // A slot that computes from itself is a loop reported elsewhere.
        own.insert(s, None);
        let again = match self.sources[s.index()].clone() {
            BuiltSource::Alias(of) => self.computed_again(of, own, scope),
            BuiltSource::VecOut(of, k) => self
                .computed_again(of, own, scope)
                .map(|of| self.anon_slot(BuiltSource::VecOut(of, k), scope)),
            BuiltSource::Op(op, start, len) => {
                let inputs =
                    self.op_inputs[start.index()..start.index() + usize::from(len)].to_vec();
                let ours: Vec<Option<SlotId>> = inputs
                    .iter()
                    .map(|&x| self.computed_again(x, own, scope))
                    .collect();
                ours.iter().any(Option::is_some).then(|| {
                    let inputs: Vec<SlotId> = (ours.iter().zip(&inputs))
                        .map(|(ours, &x)| ours.unwrap_or(x))
                        .collect();
                    let source = self.planned_source(*op, &inputs);
                    self.anon_slot(source, scope)
                })
            }
            _ => None,
        };
        // It holds what its original does: a text stays a text.
        if let Some(again) = again
            && let kind @ (ValueType::Math | ValueType::Text) = self.value_type(s)
        {
            self.typed_slots.push((again, kind));
        }
        own.insert(s, again);
        again
    }

    /// Whether the plan of slot `s` aggregates it by `op`.
    fn is_aggregate(&self, s: SlotId, op: AggOp) -> bool {
        let comp = self.slot_comp[s.index()];
        comp != CompIdx::NONE && {
            let i = self.comp_instance[comp.index()];
            !i.is_none() && {
                let inst = self.instances[i.index()];
                let pi = self.slots().port_of(comp, s);
                matches!(
                    self.compiled.plans.templates[inst.template.index()].plan(inst.elem)
                        .props
                        .get(pi),
                    Some(Source::Flow(Flow::Aggregate(a))) if a.op == op
                )
            }
        }
    }

    /// Wire `s`, a slot its plan aggregates by `op`, once the tree is built.
    /// Only such a slot, and only once.
    fn fill_aggregate(&mut self, s: SlotId, op: AggOp, source: BuiltSource) {
        // An elided port is never computed (ADR 0123).
        if Some(s) == self.elided {
            return;
        }
        let aggregate = self.is_aggregate(s, op);
        assert!(
            aggregate && matches!(self.sources[s.index()], BuiltSource::Unset),
            "{} is not a slot left to wire as {op:?}",
            self.slots().slot_label(s)
        );
        self.set_source(s, source);
    }
}

/// The build's tree for placing a spreadsheet's cells (ADR 0134): the
/// components it stamped, looked through as the view looks through them.
impl crate::components::containers::spreadsheet::placement::PlaceTree for Builder<'_> {
    type C = CompIdx;

    fn part(&self, c: CompIdx) -> crate::components::containers::spreadsheet::placement::Part {
        crate::components::containers::spreadsheet::placement::part_of(
            self.components.component_type[c.index()],
        )
    }

    fn children(&self, c: CompIdx) -> Vec<CompIdx> {
        self.child_comps(c)
    }

    fn attr(&self, c: CompIdx, name: &str) -> Option<String> {
        let mut k = c;
        loop {
            let node = self.components.dast_node[k.index()];
            if node != NodeId::NONE
                && let Some(text) =
                    crate::components::containers::spreadsheet::placement::written_attr(
                        self.compiled.dast,
                        node,
                        name,
                    )
            {
                return Some(text);
            }
            let r = self.components.referent[k.index()];
            if r == CompIdx::NONE || r == k {
                return None;
            }
            k = r;
        }
    }
}

/// The build's tree for the shared aggregate walks: the components it
/// stamped, and their slots.
impl AggregateTree for Builder<'_> {
    type C = CompIdx;
    type N = SlotId;

    fn children_of(&self, c: CompIdx) -> Vec<CompIdx> {
        self.child_comps(c)
    }

    fn type_of(&self, c: CompIdx) -> ComponentType {
        self.components.component_type[c.index()]
    }

    fn written_answer(&self, c: CompIdx) -> Option<bool> {
        let i = self.comp_instance[c.index()];
        if i.is_none() {
            return None;
        }
        let inst = self.instances[i.index()];
        let node = self.compiled.plans.templates[inst.template.index()]
            .row(inst.elem)
            .node;
        (!node.is_none() && self.compiled.dast.str(node) == "answer")
            .then(|| self.compiled.plans.unscored.contains(&node))
    }

    fn counters_start(&self) -> crate::components::containers::CountersStart {
        self.compiled.plans.counters_start
    }

    fn all_components(&self) -> Vec<CompIdx> {
        CompIdx::below(self.components.len()).collect()
    }

    fn any_component(&self, pred: &dyn Fn(ComponentType) -> bool) -> bool {
        self.components.component_type.iter().any(|&ty| pred(ty))
    }

    fn plan_props(&self, c: CompIdx) -> Option<&[Source]> {
        let i = self.comp_instance[c.index()];
        if i.is_none() {
            return None;
        }
        let inst = self.instances[i.index()];
        Some(
            &self.compiled.plans.templates[inst.template.index()]
                .plan(inst.elem)
                .props,
        )
    }

    fn is_own(&self, c: CompIdx) -> bool {
        !self.comp_instance[c.index()].is_none()
    }

    fn flag_on(&self, c: CompIdx, prop: usize) -> bool {
        let s = self.written_at(c, prop);
        if Some(s) == self.elided {
            // An elided port's source is never planned: its plan is read,
            // as the template graph reads every flag (ADR 0123).
            return matches!(
                self.plan_props(c).and_then(|props| props.get(prop)),
                Some(Source::Leaf(Leaf::Const(v))) if *v != 0.0
            );
        }
        matches!(self.sources[s.index()], BuiltSource::Const(v) if v != 0.0)
    }

    fn const_of(&self, c: CompIdx, prop: usize) -> Option<f64> {
        let s = self.written_at(c, prop);
        if Some(s) == self.elided {
            return match self.plan_props(c).and_then(|props| props.get(prop)) {
                Some(Source::Leaf(Leaf::Const(v))) => Some(*v),
                _ => None,
            };
        }
        match self.sources[s.index()] {
            BuiltSource::Const(v) => Some(v),
            _ => None,
        }
    }

    fn follows_counts_of(&self, c: CompIdx) -> bool {
        self.follows_counts.contains(&c)
    }

    fn is_iteration_item(&self, c: CompIdx) -> bool {
        let i = self.comp_instance[c.index()];
        if i.is_none() {
            return false;
        }
        let inst = self.instances[i.index()];
        self.compiled
            .plans
            .is_iteration_item(inst.template, inst.elem)
    }

    /// A build sees each pick it made.
    fn picks_at_load(&self, _: CompIdx) -> bool {
        false
    }

    fn port(&self, c: CompIdx, prop: usize) -> SlotId {
        self.slot(c, prop)
    }

    fn constant_node(&mut self, v: f64) -> SlotId {
        self.const_slot(v)
    }

    fn op_at(&mut self, at: CompIdx, spec: OpSpec, inputs: Vec<SlotId>) -> SlotId {
        let scope = self.components.scope[at.index()];
        self.op_slot(spec, &inputs, scope)
    }

    fn vec_out_at(&mut self, at: CompIdx, of: SlotId, k: u8) -> SlotId {
        let scope = self.components.scope[at.index()];
        self.anon_slot(BuiltSource::VecOut(of, k), scope)
    }

    fn fill(&mut self, s: SlotId, op: AggOp, fill: Fill<SlotId>) {
        let source = match fill {
            Fill::Alias(n) => BuiltSource::Alias(n),
            Fill::Op(spec, inputs) => self.op_source(spec, &inputs),
            Fill::Const(v) => BuiltSource::Const(v),
            Fill::Counted(v) => self.counted(s, v),
        };
        self.fill_aggregate(s, op, source);
    }

    fn set_number(&mut self, s: SlotId, counter: &Counter<SlotId>) {
        let number = match counter.before {
            None => self.counted(s, counter.known + 1.0),
            Some(b) => {
                self.is_counted(s);
                let k = self.const_slot(counter.known + 1.0);
                self.op_source(OpSpec::Add, &[b, k])
            }
        };
        // A copy a collect makes reads its original's, until it is numbered
        // at its own place (PROPERTIES-2.2, #5890).
        let comp = self.slot_comp[s.index()];
        if comp != CompIdx::NONE && !AggregateTree::is_own(self, comp) {
            self.set_source(s, number);
            self.numbered_copies.push(comp);
            return;
        }
        self.fill_aggregate(s, AggOp::Count, number);
    }

    /// A build knows each count.
    fn place(&mut self, _: CompIdx, known: f64, _: bool) -> SlotId {
        self.const_slot(known)
    }

    /// A build counts what it stamped ([`Fill::Counted`]).
    fn deeper(&self, _: CompIdx, _: SlotId) -> bool {
        false
    }

    fn deeper_comp(&self, _: CompIdx, _: CompIdx) -> bool {
        false
    }

    fn mark_counted(&mut self, s: SlotId) {
        self.is_counted(s);
    }
}
