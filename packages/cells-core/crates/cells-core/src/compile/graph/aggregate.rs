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
use crate::aggregate::{AggregateTree, Counter, Fill};
use crate::components::{AggOp, Aggregate, Collection, Scored};
use crate::program::SymKind;

/// Stamping, aggregates: credit and section numbers in the template graph, as a
/// build materializes them (`build/expand/aggregate.rs`).
impl<'c> Stamp<'c> {
    /// The sources of the document's and every section's credit and of
    /// every section's number.
    pub(super) fn aggregates(&mut self) {
        let root = self.root_children(TemplateId::new(0))[0];
        // The steps' gates first: the credits read them.
        let stepped = self.gate_steps();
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
            if let Some(Scored::Aggregates { .. }) = self.component_type(c).scored() {
                if self.aggregates_scores(c) {
                    self.credit(c);
                } else {
                    self.untracked_credit(c);
                }
            }
        }
        for (c, steps) in stepped {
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
        self.num_columns_all();
        self.grids();
        self.value_lists();
    }

    /// Every list of its iterations' values ([`AggOp::Values`]), as a
    /// build makes it: the one iteration the graph stamps standing for
    /// every iteration, a counted value.
    fn value_lists(&mut self) {
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            let c = Comp::Elem(t, e);
            let lists: Vec<(usize, Option<u8>)> = self.c.plans.templates[t.index()]
                .plan(e)
                .props
                .iter()
                .enumerate()
                .filter_map(|(pi, p)| match p {
                    Source::Flow(Flow::Aggregate(Aggregate {
                        op: AggOp::Values { first },
                        over: Collection::Iterations,
                    })) => Some((pi, *first)),
                    _ => None,
                })
                .collect();
            for (pi, first) in lists {
                let mut inputs: Vec<GraphNode> = first
                    .map(|f| self.slot(c, usize::from(f)))
                    .into_iter()
                    .collect();
                if let Body::Repeat { template } = self.c.plans.templates[t.index()].row(e).body {
                    let item = Comp::Elem(template, ElemId::from_index(0));
                    let ty = self.component_type(item);
                    if let Some(at) = ty.default_prop().and_then(|p| ty.prop_index(p)) {
                        inputs.push(self.slot(item, at));
                    }
                }
                let s = self.slot(c, pi);
                self.g.counted.push(s);
                self.set(
                    s,
                    Def::op(GraphOp::Spec(OpSpec::Sym(SymKind::ListOfMath)), inputs),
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
            let grids: Vec<(usize, u8, u8)> = self.c.plans.templates[t.index()]
                .plan(e)
                .props
                .iter()
                .enumerate()
                .filter_map(|(pi, p)| match p {
                    Source::Flow(Flow::Aggregate(Aggregate {
                        op: AggOp::Grid { rows, cols },
                        ..
                    })) => Some((pi, *rows, *cols)),
                    _ => None,
                })
                .collect();
            for (pi, rows, cols) in grids {
                let mut inputs = vec![
                    self.slot(c, usize::from(rows)),
                    self.slot(c, usize::from(cols)),
                ];
                if let Some(b) = self.grid_box(t, e) {
                    let ty = self.component_type(b);
                    if let Some(at) = ty.box_expr() {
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
        self.collected.get(&(t, e)).is_some_and(|(_, f)| *f)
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

    fn all_components(&self) -> Vec<Comp> {
        self.instances
            .iter()
            .map(|&(t, e)| Comp::Elem(t, e))
            .collect()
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

    fn port(&self, c: Comp, prop: usize) -> GraphNode {
        self.slot(c, prop)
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
            Fill::Const(v) | Fill::Counted(v) => Def::Const(Some(v)),
        };
        self.set(s, def);
    }

    fn set_number(&mut self, s: GraphNode, counter: &Counter<GraphNode>) {
        if counter.follows {
            self.g.counted.push(s);
        } else if counter.varies {
            self.g.scope_leaves.insert(s, ScopeLeaf::Varies);
        }
        let k1 = self.constant(counter.known + 1.0);
        let number = match counter.before {
            None if counter.follows => Def::op(GraphOp::Spec(OpSpec::Copy), vec![k1]),
            None => Def::Const(Some(counter.known + 1.0)),
            Some(b) => Def::op(GraphOp::Spec(OpSpec::Add), vec![b, k1]),
        };
        self.set(s, number);
    }

    /// A place past a repeat or a load-time choice is one the graph does
    /// not hold, as a section's number there is not.
    fn place(&mut self, at: Comp, known: f64, varies: bool) -> GraphNode {
        if varies {
            let t = self.template_of(at);
            let n = self.value(t, Def::Const(Some(known)));
            self.g.scope_leaves.insert(n, ScopeLeaf::Varies);
            n
        } else {
            self.constant(known)
        }
    }

    fn step_gate(&self, k: Comp) -> Option<(Comp, GraphNode)> {
        self.step_gates.get(&k).copied()
    }

    fn set_step_gate(&mut self, k: Comp, of: Comp, gate: GraphNode) {
        self.step_gates.insert(k, (of, gate));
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
