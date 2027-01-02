//! Aggregates in the template graph, as a build materializes them
//! (`build/expand/aggregate.rs`) from the tree it stamped, by the walks the
//! two share ([`crate::aggregate`]): the credits, the steps, the check
//! work credits and the numbers. What differs is here: the tree is the
//! stamping's ([`Stamp::children`]): an element's children, an
//! iteration's or an option's root, a conditional content's cases, a
//! collect's copies, and the `$ref` children as placed. A scored item may
//! be a copy: a `$ref` child or a collect's copy of an answer reads
//! through its own ports.
//!
//! A collection that crosses a repeat makes the aggregate a counted value
//! (ADR 0028), listed as such; a number past a repeat or a load-time
//! choice is a scope constant the graph does not hold (ADR 0037).

use super::*;
use crate::aggregate::{AggregateTree, COUNTED_TUPLE, Counter, Fill, rigid_opts, rigid_vertex};
use crate::components::containers::section::{FULL_NUMBER, join_with};
use crate::components::{AggOp, Aggregate, Collection, Scored};
use crate::program::SymKind;
use crate::program::texts::Sep;

/// Stamping, aggregates: credit and section numbers in the template graph, as a
/// build materializes them (`build/expand/aggregate.rs`).
impl<'c> Stamp<'c> {
    /// The sources of the document's and every section's credit and of
    /// every section's number.
    pub(super) fn aggregates(&mut self) {
        let root = self.root_children(TemplateId::new(0))[0];
        let stepped = self.stepped();
        // A root boxed for an error of its own (`<document lang="es">`,
        // an attribute nothing reads) holds no credit.
        if self
            .component_type(root)
            .aggregate_prop(AggOp::Credit, Collection::ScoredItems)
            .is_some()
        {
            self.credit(root);
        }
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            let c = Comp::Elem(t, e);
            // A document in the document (#5574).
            if c != root && self.component_type(c).plays(Role::Root) {
                self.credit(c);
            }
            if let Some(Scored::Aggregates { .. }) = self.component_type(c).scored() {
                if self.aggregates_scores(c).ever() {
                    self.credit(c);
                } else {
                    self.untracked_credit(c);
                }
            }
        }
        for (c, steps) in stepped {
            if matches!(c, Comp::Made(_)) {
                continue;
            }
            self.credit(c);
            self.completed(c, &steps);
        }
        // Whether what each container holds was just submitted (ADR 0097).
        self.just_submitted(root);
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            let c = Comp::Elem(t, e);
            if c != root {
                self.just_submitted(c);
            }
        }
        self.check_work_credits(root);
        self.number_all(root);
        self.numbers_of_copies();
        self.num_columns_all();
        self.grids();
        self.value_lists();
        self.rigid_shapes();
        self.point_measures();
        self.spreadsheets();
    }

    /// Every spreadsheet's placed cells, as a build places them (ADR
    /// 0134): how far they reach, a counted value, placed over the one
    /// iteration the graph stamps; and its grid's place's text, the one
    /// place standing for every place, any of the cells under the
    /// spreadsheet or the place's own `typed`, whichever a build places
    /// there: a choose over all of them, each read and each written.
    fn spreadsheets(&mut self) {
        use crate::components::containers::spreadsheet::placement::{self, Part, Sheet};
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            let c = Comp::Elem(t, e);
            let Some(sheet) = Sheet::of(self.component_type(c)) else {
                continue;
            };
            let placed = placement::place(&*self, c);
            if !placed.looked_through {
                for k in &placed.displaced {
                    if let Comp::Elem(kt, ke) = *k {
                        let node = self.c.plans.templates[kt.index()].row(ke).node;
                        if node != NodeId::NONE {
                            self.g.displaced_cells.push(node);
                        }
                    }
                }
            }
            for (at, v) in [(sheet.rows_at, placed.rows), (sheet.cols_at, placed.cols)] {
                let s = self.slot(c, at);
                self.g.counted.push(s);
                self.set(s, Def::Const(Known::of(v as f64)));
            }
            // Every cell under it, whatever its place.
            let mut cells = Vec::new();
            let mut stack = self.children(c);
            while let Some(k) = stack.pop() {
                let ty = self.component_type(k);
                if ty == sheet.grid {
                    continue;
                }
                if placement::part_of(ty) == Part::Cell {
                    cells.push(self.slot(k, sheet.cell_text));
                } else {
                    stack.extend(self.children(k));
                }
            }
            let grid = self
                .children(c)
                .into_iter()
                .find(|&k| self.component_type(k) == sheet.grid);
            let Some(Comp::Elem(gt, ge)) = grid else {
                continue;
            };
            let Some(p) = self.grid_box(gt, ge) else {
                continue;
            };
            let pt = self.template_of(p);
            // Which one a build places: a value of the place's scope.
            let which = self.value(pt, Def::Const(Known::of(0.0)));
            self.g.scope_leaves.insert(which, ScopeLeaf::Varies);
            // As the grid's formulas read it: computed in the source, where
            // it is a cell an extend shares (#4026).
            let seen = self.slot(p, sheet.place_sheet_text);
            if matches!(
                self.plan_props(p)
                    .and_then(|props| props.get(sheet.place_sheet_text)),
                Some(Source::Flow(Flow::Aggregate(_)))
            ) {
                let text = self.slot(p, sheet.place_text);
                let source = self
                    .source_box(c, sheet.grid)
                    .map(|b| self.slot(b, sheet.place_evaluated));
                let def = match source {
                    None => Def::Alias(text),
                    Some(theirs) => Def::op(
                        GraphOp::Spec(OpSpec::Vec(crate::program::VecOp::Choose { n: 2 })),
                        vec![which, text, theirs],
                    ),
                };
                self.set(seen, def);
            }
            let mut inputs = vec![self.slot(p, sheet.place_typed)];
            inputs.extend(cells);
            // A choose reads at most so many: chooses of chooses past it.
            while inputs.len() > 200 {
                let chunks: Vec<Vec<GraphNode>> = inputs.chunks(200).map(<[_]>::to_vec).collect();
                inputs = chunks
                    .into_iter()
                    .map(|chunk| {
                        let n = crate::limits::byte(chunk.len());
                        let args = std::iter::once(which).chain(chunk).collect();
                        self.op(pt, OpSpec::Vec(crate::program::VecOp::Choose { n }), args)
                    })
                    .collect();
            }
            let n = crate::limits::byte(inputs.len());
            let args = std::iter::once(which).chain(inputs).collect();
            let s = self.slot(p, sheet.place_text);
            self.set(
                s,
                Def::op(
                    GraphOp::Spec(OpSpec::Vec(crate::program::VecOp::Choose { n })),
                    args,
                ),
            );
        }
    }

    /// Every list of its iterations' values ([`AggOp::Values`]), as a
    /// build makes it: the one iteration the graph stamps standing for
    /// every iteration, a counted value.
    fn value_lists(&mut self) {
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            let c = Comp::Elem(t, e);
            // Each a list of values, or of products where each iteration
            // holds several (ADR 0136).
            let lists: Vec<(usize, Option<u8>, Collection, bool)> = self.c.plans.templates
                [t.index()]
            .plan(e)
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
            for (pi, first, over, products) in lists {
                // (expression, value) pairs (`SymKind::ListOfMath`).
                let mut inputs: Vec<GraphNode> = first
                    .map(|f| self.slot(c, usize::from(f)))
                    .into_iter()
                    .flat_map(|s| [s, s])
                    .collect();
                let items: Vec<Comp> = match over {
                    // A collect's copies, each a stand-in for every
                    // iteration it gathers from.
                    Collection::Gathered => self
                        .collected
                        .get(&(t, e))
                        .map(|gathered| gathered.copies.clone())
                        .unwrap_or_default(),
                    _ => match self.c.plans.templates[t.index()].row(e).body {
                        // A function iterates': its item. A repeat's: the
                        // components of the one iteration the graph stamps.
                        Body::Repeat { template }
                            if self.component_type(c).def().machinery
                                == Some(crate::components::Machinery::FunctionIterates) =>
                        {
                            vec![Comp::Elem(template, ElemId::from_index(0))]
                        }
                        Body::Repeat { template } => self.wrapped(template),
                        _ => Vec::new(),
                    },
                };
                // The one stamped iteration's components: an entry's worth.
                let per = crate::limits::byte(items.len());
                let gated = !products && items.iter().any(|&k| self.shown_gate(k).is_some());
                if gated && let [s, ..] = inputs[..] {
                    inputs = vec![self.constant(1.0), s, s];
                }
                for item in items {
                    if gated {
                        let shown = self.shown_gate(item);
                        let shown = shown.unwrap_or_else(|| self.constant(1.0));
                        inputs.push(shown);
                    }
                    // A conditional, as the case it shows (#3822).
                    let item = self.case_stand_in(item).unwrap_or(item);
                    let ty = self.component_type(item);
                    // The expression its value stands for, a math's handle,
                    // and the value, a lowered math's or a number's number.
                    let coords = ty
                        .lists_as_coords()
                        .then(|| ty.default_sel())
                        .flatten()
                        .and_then(|sel| self.sel_slots(item, sel));
                    let counted = coords.is_some().then(|| ty.counted_coords()).flatten();
                    let pair = match (coords, ty.math_list_ports()) {
                        // As many of them as it has (#2989).
                        (Some(_), _) if let Some(ports) = counted => {
                            let xs = ports.into_iter().map(|p| self.slot(item, p)).collect();
                            (self.op(t, COUNTED_TUPLE, xs), self.constant(f64::NAN))
                        }
                        // A point's or a vector's coordinates: the tuple of
                        // them, one alone its number.
                        (Some(xs), _) => {
                            let missing = self.missing();
                            let xs: Vec<GraphNode> =
                                xs.into_iter().map(|x| x.unwrap_or(missing)).collect();
                            match xs[..] {
                                [one] => (self.constant(f64::NAN), one),
                                _ => {
                                    let n = crate::limits::byte(xs.len());
                                    let tuple =
                                        self.op(t, OpSpec::Sym(SymKind::Tuple { n, kinds: 0 }), xs);
                                    (tuple, self.constant(f64::NAN))
                                }
                            }
                        }
                        (None, Some((expr, value))) => (
                            match expr {
                                Some(x) => self.slot(item, x),
                                None => self.constant(f64::NAN),
                            },
                            self.slot(item, value),
                        ),
                        // A value the element types: read as a number here;
                        // the build reads it as its cell is typed.
                        (None, None) => match ty
                            .value_typed_by_element()
                            .then(|| ty.default_prop().and_then(|p| ty.prop_index(p)))
                            .flatten()
                        {
                            Some(value) => (self.constant(f64::NAN), self.slot(item, value)),
                            None => (self.constant(f64::NAN), self.constant(f64::NAN)),
                        },
                    };
                    inputs.extend([pair.0, pair.1]);
                }
                let s = self.slot(c, pi);
                self.g.counted.push(s);
                let kind = if products {
                    SymKind::ListOfProducts { per }
                } else if gated {
                    SymKind::ListOfShown
                } else {
                    SymKind::ListOfMath
                };
                self.set(s, Def::op(GraphOp::Spec(OpSpec::Sym(kind)), inputs));
            }
        }
    }

    /// The instruction of each rigid shape over its iterations' points
    /// ([`AggOp::Rigid`]), over what its one stamped iteration's are given,
    /// and those points its outputs, each a counted value.
    fn rigid_shapes(&mut self) {
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            let row = self.c.plans.templates[t.index()].row(e);
            let Body::Repeat { template } = row.body else {
                continue;
            };
            let props = &self.c.plans.templates[t.index()].plan(e).props;
            let Some((at, opts)) = props.iter().enumerate().find_map(rigid_opts) else {
                continue;
            };
            let c = Comp::Elem(t, e);
            let mut vertices = Vec::new();
            let mut given = Vec::new();
            for item in self.wrapped(template) {
                let Comp::Elem(it, ie) = item else { continue };
                for (pi, p) in
                    (self.c.plans.templates[it.index()].plan(ie).props.iter()).enumerate()
                {
                    if let Some(of) = rigid_vertex(p) {
                        vertices.push(self.slot(item, pi));
                        given.push(self.slot(item, of));
                    }
                }
            }
            let n = crate::limits::byte(vertices.len() / 2);
            given.extend((1..=3 + usize::from(opts.counted)).map(|k| self.slot(c, at + k)));
            let head = self.slot(c, at);
            self.g.counted.push(head);
            let spec = OpSpec::Vec(crate::program::VecOp::Shape { n, opts });
            self.set(head, Def::op(GraphOp::Spec(spec), given));
            for (k, s) in vertices.into_iter().enumerate() {
                let def = match crate::limits::byte(k) {
                    0 => Def::Alias(head),
                    k => Def::VecOut(head, k),
                };
                self.g.counted.push(s);
                self.set(s, def);
            }
        }
    }

    /// The coordinates of the points `c`'s one stamped iteration holds,
    /// and what is measured of them ([`AggOp::PointsMean`],
    /// [`AggOp::PointsMeasure`]), each a counted value.
    fn point_measures(&mut self) {
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            let c = Comp::Elem(t, e);
            let measures: Vec<(usize, AggOp)> = self.c.plans.templates[t.index()]
                .plan(e)
                .props
                .iter()
                .enumerate()
                .filter_map(|(pi, p)| match p {
                    Source::Flow(Flow::Aggregate(a)) if a.op.over_points(0).is_some() => {
                        Some((pi, a.op))
                    }
                    _ => None,
                })
                .collect();
            if measures.is_empty() {
                continue;
            }
            let Body::Repeat { template } = self.c.plans.templates[t.index()].row(e).body else {
                continue;
            };
            let missing = self.missing();
            let mut coords = Vec::new();
            let mut dims = Vec::new();
            for item in self.wrapped(template) {
                let sel = self.component_type(item).default_sel();
                let xy = sel.and_then(|sel| self.sel_slots(item, sel));
                coords.extend(xy.into_iter().flatten().map(|x| x.unwrap_or(missing)));
                if let Some(n) = self.component_type(item).prop_index("numDimensions") {
                    dims.push(self.slot(item, n));
                }
            }
            // Whether they are all in the plane, as a build has it.
            let in_plane = (!dims.is_empty()).then(|| {
                let n = crate::limits::byte(dims.len());
                let op = crate::program::Reduction::Max;
                let most = self.op(
                    t,
                    OpSpec::Vec(crate::program::VecOp::Reduce { op, n }),
                    dims,
                );
                let two = self.constant(2.0);
                self.op(t, OpSpec::Eq, vec![most, two])
            });
            let mut heads: Vec<(crate::program::VecOp, GraphNode)> = Vec::new();
            for (pi, op) in measures {
                let Some((spec, k, _)) = op.over_points(coords.len() / 2) else {
                    continue;
                };
                let head = match heads.iter().find(|(s, _)| *s == spec) {
                    Some(&(_, head)) => head,
                    None => {
                        let head = self.op(t, OpSpec::Vec(spec), coords.clone());
                        heads.push((spec, head));
                        head
                    }
                };
                let of = match k {
                    0 => head,
                    k => self.value(t, Def::VecOut(head, k)),
                };
                let s = self.slot(c, pi);
                self.g.counted.push(s);
                let op = GraphOp::Spec(OpSpec::Vec(crate::program::VecOp::Choose { n: 1 }));
                self.set(
                    s,
                    match in_plane {
                        Some(p) => Def::op(op, vec![p, of]),
                        None => Def::Alias(of),
                    },
                );
            }
        }
    }

    /// Every matrix input's grid (ADR 0045), as a build makes it: the
    /// matrix of its boxes' expressions over its size, the one box the
    /// graph stamps standing for every box, a counted value.
    fn grids(&mut self) {
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            let c = Comp::Elem(t, e);
            let grids: Vec<(usize, u8, u8, bool)> = self.c.plans.templates[t.index()]
                .plan(e)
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
            for (pi, rows, cols, immediate) in grids {
                let mut inputs = vec![
                    self.slot(c, usize::from(rows)),
                    self.slot(c, usize::from(cols)),
                ];
                if let Some(b) = self.grid_box(t, e) {
                    let ty = self.component_type(b);
                    if let Some(at) = ty.box_expr(immediate) {
                        inputs.push(self.slot(b, at));
                    }
                }
                let s = self.slot(c, pi);
                self.g.counted.push(s);
                self.set(
                    s,
                    Def::op(GraphOp::Spec(OpSpec::Sym(SymKind::Grid)), inputs),
                );
            }
        }
    }

    /// The box of repeat `e` of template `t` whose item repeats in turn:
    /// the item of its item.
    fn grid_box(&self, t: TemplateId, e: ElemId) -> Option<Comp> {
        let Body::Repeat { template: rows } = self.c.plans.templates[t.index()].row(e).body else {
            return None;
        };
        let row = ElemId::from_index(0);
        let Body::Repeat { template: cols } = self.c.plans.templates[rows.index()].row(row).body
        else {
            return None;
        };
        Some(Comp::Elem(cols, ElemId::from_index(0)))
    }

    /// The place of the grid of the spreadsheet `c` extends, if it extends
    /// one.
    fn source_box(&self, c: Comp, grid: ComponentType) -> Option<Comp> {
        let mut at = c;
        for _ in 0..64 {
            let Comp::Elem(t, e) = at else { return None };
            at = *self.extends.get(&(t, e))?;
            let found = (self.children(at).into_iter()).find(|&k| self.component_type(k) == grid);
            if let Some(Comp::Elem(gt, ge)) = found {
                return self.grid_box(gt, ge);
            }
        }
        None
    }

    /// How many repeats' iterations enclose template `t`.
    fn repeats_around(&self, mut t: TemplateId) -> usize {
        let mut n = 0;
        while let Some((pt, pe)) = self.c.plans.templates[t.index()].parent {
            if matches!(
                self.c.plans.templates[pt.index()].row(pe).body,
                Body::Repeat { .. }
            ) {
                n += 1;
            }
            t = pt;
        }
        n
    }

    /// Whether collect `c` follows the counts of the repeats it gathers
    /// from.
    fn follows_counts(&self, c: Comp) -> bool {
        let Comp::Elem(t, e) = c else { return false };
        self.collected
            .get(&(t, e))
            .is_some_and(|gathered| gathered.follows)
    }

    /// Whether `c` is a load-time choice (a `<select>`), whose picks a
    /// build makes.
    fn picks_at_load(&self, c: Comp) -> bool {
        let Comp::Elem(t, e) = c else { return false };
        match self.c.plans.templates[t.index()].row(e).body {
            Body::Choice(cid) => !self.c.plans.choices[cid.index()].reactive,
            _ => false,
        }
    }
}

/// The template graph's tree for placing a spreadsheet's cells (ADR
/// 0130), one iteration standing for every iteration.
impl crate::components::containers::spreadsheet::placement::PlaceTree for Stamp<'_> {
    type C = Comp;

    fn part(&self, c: Comp) -> crate::components::containers::spreadsheet::placement::Part {
        crate::components::containers::spreadsheet::placement::part_of(self.component_type(c))
    }

    fn children(&self, c: Comp) -> Vec<Comp> {
        Stamp::children(self, c)
    }

    /// As written on it, else on what it extends, as the build's.
    fn attr(&self, c: Comp, name: &str) -> Option<String> {
        let mut c = c;
        for _ in 0..64 {
            let Comp::Elem(t, e) = c else { return None };
            let node = self.c.plans.templates[t.index()].row(e).node;
            if node != NodeId::NONE
                && let Some(text) =
                    crate::components::containers::spreadsheet::placement::written_attr(
                        self.c.dast,
                        node,
                        name,
                    )
            {
                return Some(text);
            }
            c = *self.extends.get(&(t, e))?;
        }
        None
    }
}

/// The template graph's tree for the shared aggregate walks: its
/// components, one iteration standing for every iteration, and its nodes.
impl AggregateTree for Stamp<'_> {
    type C = Comp;
    type N = GraphNode;

    fn children_of(&self, c: Comp) -> Vec<Comp> {
        self.children(c)
    }

    fn type_of(&self, c: Comp) -> ComponentType {
        self.component_type(c)
    }

    fn written_answer(&self, c: Comp) -> Option<bool> {
        let Comp::Elem(t, e) = c else { return None };
        let node = self.c.plans.templates[t.index()].row(e).node;
        (!node.is_none() && self.c.dast.str(node) == "answer")
            .then(|| self.c.plans.unscored.contains(&node))
    }

    fn counters_start(&self) -> crate::components::containers::CountersStart {
        self.c.plans.counters_start
    }

    fn all_components(&self) -> Vec<Comp> {
        self.instances
            .iter()
            .map(|&(t, e)| Comp::Elem(t, e))
            .collect()
    }

    fn any_component(&self, pred: &dyn Fn(ComponentType) -> bool) -> bool {
        self.instances
            .iter()
            .any(|&(t, e)| pred(self.component_type(Comp::Elem(t, e))))
    }

    fn plan_props(&self, c: Comp) -> Option<&[Source]> {
        let Comp::Elem(t, e) = c else { return None };
        Some(&self.c.plans.templates[t.index()].plan(e).props)
    }

    fn is_own(&self, c: Comp) -> bool {
        matches!(c, Comp::Elem(..))
    }

    fn flag_on(&self, c: Comp, prop: usize) -> bool {
        matches!(
            self.plan_props(c).and_then(|props| props.get(prop)),
            Some(Source::Leaf(Leaf::Const(v))) if *v != 0.0
        )
    }

    fn const_of(&self, c: Comp, prop: usize) -> Option<f64> {
        match self.plan_props(c).and_then(|props| props.get(prop)) {
            Some(Source::Leaf(Leaf::Const(v))) => Some(*v),
            _ => None,
        }
    }

    fn follows_counts_of(&self, c: Comp) -> bool {
        self.follows_counts(c)
    }

    fn picks_at_load(&self, c: Comp) -> bool {
        Stamp::picks_at_load(self, c)
    }

    fn picks_vary(&self, c: Comp) -> bool {
        let Comp::Elem(t, e) = c else { return false };
        let Body::Choice(cid) = self.c.plans.templates[t.index()].row(e).body else {
            return false;
        };
        let def = &self.c.plans.choices[cid.index()];
        !def.reactive && (def.branches.len() != 1 || def.num_to_select != Some(1))
    }

    fn is_iteration_item(&self, c: Comp) -> bool {
        matches!(c, Comp::Elem(t, e) if self.c.plans.is_iteration_item(t, e))
    }

    fn port(&self, c: Comp, prop: usize) -> GraphNode {
        self.slot(c, prop)
    }

    /// A repeat's count, or a load-time choice's `numToSelect`, the port
    /// past its props (`num_to_select_port`), when it has one; the counts
    /// a collect follows (#5890).
    fn count_nodes(&self, c: Comp) -> Vec<GraphNode> {
        let Comp::Elem(t, e) = c else {
            return Vec::new();
        };
        if let Some(gathered) = self.collected.get(&(t, e)) {
            return gathered.counts.clone();
        }
        let ty = self.component_type(c);
        ty.count_prop()
            .or_else(|| self.picks_at_load(c).then(|| ty.prop_defs().len()))
            .filter(|&p| p < self.g.n_ports[t.index()][e.index()] as usize)
            .map(|p| self.slot(c, p))
            .into_iter()
            .collect()
    }

    fn constant_node(&mut self, v: f64) -> GraphNode {
        self.constant(v)
    }

    fn op_at(&mut self, at: Comp, spec: OpSpec, inputs: Vec<GraphNode>) -> GraphNode {
        let t = self.template_of(at);
        self.op(t, spec, inputs)
    }

    fn vec_out_at(&mut self, at: Comp, of: GraphNode, k: u8) -> GraphNode {
        let t = self.template_of(at);
        self.value(t, Def::VecOut(of, k))
    }

    /// A counted constant is the constant: the graph lists it as counted
    /// where a collection crosses a repeat ([`AggregateTree::deeper`]).
    fn fill(&mut self, s: GraphNode, _: AggOp, fill: Fill<GraphNode>) {
        let def = match fill {
            Fill::Alias(n) => Def::Alias(n),
            Fill::Op(spec, inputs) => Def::op(GraphOp::Spec(spec), inputs),
            Fill::Const(v) | Fill::Counted(v) => Def::Const(Known::of(v)),
        };
        self.set(s, def);
    }

    fn set_number(&mut self, s: GraphNode, counter: &Counter<GraphNode>) {
        if !counter.counts.is_empty() {
            self.g.number_counts.push((s, counter.counts.clone()));
        }
        if counter.follows {
            self.g.counted.push(s);
        } else if counter.varies {
            self.g.scope_leaves.insert(s, ScopeLeaf::Varies);
        }
        let k1 = self.constant(counter.known + 1.0);
        let number = match counter.before {
            None if counter.follows => Def::op(GraphOp::Spec(OpSpec::Copy), vec![k1]),
            None => Def::Const(Known::of(counter.known + 1.0)),
            Some(b) => Def::op(GraphOp::Spec(OpSpec::Add), vec![b, k1]),
        };
        self.set(s, number);
    }

    /// A count past a repeat or a load-time choice is one the graph does
    /// not hold, as a section's number there is not.
    fn place(&mut self, at: Comp, known: f64, varies: bool) -> GraphNode {
        if varies {
            let t = self.template_of(at);
            let n = self.value(t, Def::Const(Known::of(known)));
            self.g.scope_leaves.insert(n, ScopeLeaf::Varies);
            n
        } else {
            self.constant(known)
        }
    }

    fn deeper(&self, c: Comp, n: GraphNode) -> bool {
        self.repeats_around(self.g.nodes[n.index()].template)
            > self.repeats_around(self.template_of(c))
    }

    fn deeper_comp(&self, c: Comp, k: Comp) -> bool {
        self.repeats_around(self.template_of(k)) > self.repeats_around(self.template_of(c))
    }

    fn mark_counted(&mut self, s: GraphNode) {
        self.g.counted.push(s);
    }
}

impl Stamp<'_> {
    /// What each section a collect gathers computes from its number, which
    /// is its own (PROPERTIES-2.2, #5890), as the build computes it again
    /// (`Builder::recompute_numbered_copies`).
    fn numbers_of_copies(&mut self) {
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            let Some(copies) = self.collected.get(&(t, e)).map(|g| g.copies.clone()) else {
                continue;
            };
            // The numbered component the collect is in.
            let mut up = self.enclosing(t, e);
            let (mut parent, mut lists) = (None, None);
            while let Some((ut, ue)) = up {
                let ty = self.component_type(Comp::Elem(ut, ue));
                let numbered = ty.def().numbered;
                if lists.is_none() && !ty.passes_list_items() {
                    lists = Some(
                        (numbered.and_then(|n| n.as_list))
                            .is_some_and(|p| self.flag_on(Comp::Elem(ut, ue), p)),
                    );
                }
                if numbered.is_some() {
                    parent = Some((Comp::Elem(ut, ue), ty));
                    break;
                }
                up = self.enclosing(ut, ue);
            }
            let parent = parent
                .filter(|_| lists != Some(true))
                .and_then(|(c, ty)| Some(self.slot(c, ty.prop_index(FULL_NUMBER)?)));
            for copy in copies {
                let ty = self.component_type(copy);
                let Some(number) = ty.aggregate_prop(AggOp::Count, Collection::SectionsThrough)
                else {
                    continue;
                };
                let Some(&of) = self.copy_origin.get(&copy) else {
                    continue;
                };
                // A section in it reads it through its copy's (the build's).
                self.g.view_reads.extend(parent);
                let n = self.slot(copy, number);
                let mut own: FxMap<GraphNode, Option<GraphNode>> = FxMap::default();
                own.insert(self.slot(of, number), Some(n));
                if let Some(pi) = ty.prop_index(FULL_NUMBER) {
                    let full = self.full_number_of_copy(t, of, n, parent);
                    own.insert(self.slot(of, pi), Some(full));
                    self.set(self.slot(copy, pi), Def::Alias(full));
                }
                for pi in (0..ty.prop_defs().len()).filter(|&pi| pi != number) {
                    let (ours, theirs) = (self.slot(copy, pi), self.slot(of, pi));
                    if self.g.defs[ours.index()] == Def::Alias(theirs)
                        && let Some(again) = self.computed_again(t, theirs, &mut own)
                    {
                        self.set(ours, Def::Alias(again));
                    }
                }
            }
        }
    }

    /// The full number of a section whose own is node `n`, a copy of `of`
    /// placed in a section whose full number is `parent`.
    fn full_number_of_copy(
        &mut self,
        t: TemplateId,
        of: Comp,
        n: GraphNode,
        parent: Option<GraphNode>,
    ) -> GraphNode {
        let mut written = of;
        while let Some(&from) = self.copy_origin.get(&written) {
            written = from;
        }
        let numbered = self.component_type(of).def().numbered;
        let item = numbered
            .and_then(|n| n.list_item)
            .is_some_and(|p| self.flag_on(written, p));
        let own = self.op(t, join_with(1, Sep::Dot), vec![n]);
        let (Some(parent), Some(numbered), false) = (parent, numbered, item) else {
            return own;
        };
        let include = self.const_of(written, numbered.include_parent);
        if include == Some(0.0) {
            return own;
        }
        let with_parent = self.op(t, join_with(2, Sep::Dot), vec![parent, n]);
        if include.is_some() {
            return with_parent;
        }
        let one = self.constant(1.0);
        let includes = self.slot(of, numbered.include_parent);
        let pick = self.op(t, OpSpec::Add, vec![includes, one]);
        self.op(
            t,
            OpSpec::Vec(crate::program::VecOp::Choose { n: 2 }),
            vec![pick, own, with_parent],
        )
    }

    /// Node `n` computed again from the nodes `own` has for some of what
    /// it is computed from; None for one computed from none of them.
    fn computed_again(
        &mut self,
        t: TemplateId,
        n: GraphNode,
        own: &mut FxMap<GraphNode, Option<GraphNode>>,
    ) -> Option<GraphNode> {
        if let Some(&known) = own.get(&n) {
            return known;
        }
        own.insert(n, None);
        let again = match self.g.defs[n.index()].clone() {
            Def::Alias(of) => self.computed_again(t, of, own),
            Def::VecOut(of, k) => self
                .computed_again(t, of, own)
                .map(|of| self.value(t, Def::VecOut(of, k))),
            Def::Op(op) => {
                let ours: Vec<Option<GraphNode>> = (op.inputs().iter())
                    .map(|&x| self.computed_again(t, x, own))
                    .collect();
                ours.iter().any(Option::is_some).then(|| {
                    let inputs = (ours.iter().zip(op.inputs()))
                        .map(|(ours, &x)| ours.unwrap_or(x))
                        .collect();
                    self.value(t, Def::op(*op, inputs))
                })
            }
            Def::Unset | Def::Given(_) | Def::Const(_) => None,
        };
        own.insert(n, again);
        again
    }
}
