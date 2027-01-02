//! The refuse analysis over the template graph's definitions (ADR 0026,
//! ADR 0032 step 8): a warning for each interactive prop whose request
//! would be refused and a note for each whose request would be dropped,
//! once per template element, by the rule the tick applies to the program
//! (`program::refuse`).

use super::define::Defined;
use super::*;
use crate::compile::FxMap;
use crate::diagnostics::Diagnostic;
use crate::program::refuse::{self, Finding, Graph, NodeKind as RefuseKind};

/// The graph's cells as the refuse analysis reads them: a cell is named
/// by the node its aliases merged under, a node by the defining node of
/// an operator.
struct Cells<'a> {
    g: &'a TemplateGraph,
    d: &'a Defined,
    /// The cells after the head that a vector operator writes, each with
    /// its place among the operator's outputs, by its defining node.
    vec_outs: FxMap<GraphNode, Vec<(u8, GraphNode)>>,
    c: CompiledRef<'a>,
    /// The formulas asked about, each leaf numbered by its input, made as
    /// they are (the compile has no engine): most documents ask about none.
    engine: std::cell::OnceCell<std::cell::RefCell<crate::sym::Engine>>,
    formulas: std::cell::RefCell<FxMap<u32, crate::sym::Handle>>,
}

impl<'a> Cells<'a> {
    fn new(g: &'a TemplateGraph, d: &'a Defined, c: CompiledRef<'a>) -> Self {
        let mut outs: FxMap<GraphNode, Vec<(u8, GraphNode)>> = FxMap::default();
        for (s, def) in g.defs.iter().enumerate() {
            let s = GraphNode::from_index(s);
            if let Def::VecOut(head, k) = *def
                && d.defines(s)
            {
                let op = d.def(d.cell_of(head));
                outs.entry(op).or_default().push((k, d.cell_of(s)));
            }
        }
        let vec_outs = outs
            .into_iter()
            .map(|(op, mut outs)| {
                outs.order();
                (op, outs)
            })
            .collect();
        Cells {
            g,
            d,
            vec_outs,
            c,
            engine: Default::default(),
            formulas: Default::default(),
        }
    }

    /// The template of `node`, a formula whose value is asked of its leaves
    /// ([`Post::solves`]), its leaves numbered by input.
    fn formula(&self, node: GraphNode) -> Option<crate::sym::Handle> {
        let Def::Op(op) = &self.g.defs[node.index()] else {
            return None;
        };
        let GraphOp::Template(k) = **op else {
            return None;
        };
        let template = &self.g.templates[k as usize];
        if !template.post.solves() || !template.writes_through() {
            return None;
        }
        if let Some(&h) = self.formulas.borrow().get(&k) {
            return Some(h);
        }
        let mut engine = self.engine().borrow_mut();
        let tree = template.tree(self.c, &mut engine, &mut |k| k)?;
        let h = engine.import(&tree);
        self.formulas.borrow_mut().insert(k, h);
        Some(h)
    }

    fn engine(&self) -> &std::cell::RefCell<crate::sym::Engine> {
        self.engine.get_or_init(Default::default)
    }

    /// What `node` stands for one of, where it is what a load-time pick of
    /// several options shows (`Stamp::reading`): the build reads the one
    /// picked alone.
    fn options(&self, node: GraphNode) -> Option<&[GraphNode]> {
        (self.g.select_reads.get(&node)).map(|options| &options[..])
    }

    fn def(&self, cell: GraphNode) -> &Def {
        &self.g.defs[self.d.def(cell).index()]
    }

    /// Whether `cell` is a constant as the program will have it: a
    /// constant, or a given value no student's action can write. A math
    /// handle's value is the engine's, and not zero.
    fn constant(&self, cell: GraphNode) -> Option<f64> {
        match *self.def(cell) {
            Def::Const(v) => Some(v.get().unwrap_or(f64::NAN)),
            Def::Given(v) if !self.d.essential[self.d.def(cell).index()] => {
                Some(v.get().unwrap_or(f64::NAN))
            }
            _ => None,
        }
    }
}

impl Graph for Cells<'_> {
    type Cell = GraphNode;
    type Node = GraphNode;

    fn n_cells(&self) -> usize {
        self.g.nodes.len()
    }

    fn n_nodes(&self) -> usize {
        self.g.nodes.len()
    }

    fn producer(&self, cell: GraphNode) -> Option<GraphNode> {
        let d = self.d.def(cell);
        match self.g.defs[d.index()] {
            Def::Op(..) => Some(d),
            Def::VecOut(head, _) => Some(self.d.def(self.d.cell_of(head))),
            _ => None,
        }
    }

    fn inputs(&self, node: GraphNode) -> impl Iterator<Item = GraphNode> + '_ {
        let inputs: &[GraphNode] = match (&self.g.defs[node.index()], self.options(node)) {
            (_, Some(options)) => options,
            (Def::Op(o), None) => o.inputs(),
            _ => &[],
        };
        inputs.iter().map(|&s| self.d.cell_of(s))
    }

    fn outputs(&self, node: GraphNode) -> impl Iterator<Item = GraphNode> + '_ {
        self.output_reads(node).map(|(c, _)| c)
    }

    fn output_reads(&self, node: GraphNode) -> impl Iterator<Item = (GraphNode, u64)> + '_ {
        let vec = match &self.g.defs[node.index()] {
            Def::Op(op) => match **op {
                GraphOp::Spec(OpSpec::Vec(v)) => Some(v),
                _ => None,
            },
            _ => None,
        };
        let mask = move |k: u8| vec.map_or(u64::MAX, |v| v.output_reads(k as usize));
        std::iter::once((self.d.cell_of(node), mask(0))).chain(
            self.vec_outs
                .get(&node)
                .into_iter()
                .flatten()
                .map(move |&(k, c)| (c, mask(k))),
        )
    }

    fn writes(&self, node: GraphNode) -> u64 {
        if self.options(node).is_some() {
            return u64::MAX;
        }
        match &self.g.defs[node.index()] {
            Def::Op(op) => match **op {
                GraphOp::Spec(spec) => spec.writes(),
                // A `<matrix>`'s template writes its entries (ADR 0060), a
                // `<math>`'s the leaf it is solved for ([`Self::reach`]).
                GraphOp::Template(k) if self.g.templates[k as usize].writes_through() => u64::MAX,
                GraphOp::Template(_) => 0,
            },
            _ => 0,
        }
    }

    fn kind(&self, node: GraphNode) -> RefuseKind {
        // As a choice among values: a path through one option, not through
        // all of them.
        if self.options(node).is_some() {
            return RefuseKind::Vector;
        }
        match &self.g.defs[node.index()] {
            Def::Op(op) => match **op {
                // A sequence's entry has no way back, as a scalar with none.
                GraphOp::Spec(OpSpec::Vec(VecOp::SequenceEntry { .. })) => RefuseKind::Scalar,
                GraphOp::Spec(OpSpec::Vec(_)) => RefuseKind::Vector,
                GraphOp::Spec(OpSpec::Sym(_)) | GraphOp::Template(_) => RefuseKind::Symbolic,
                GraphOp::Spec(_) => RefuseKind::Scalar,
            },
            _ => RefuseKind::Scalar,
        }
    }

    fn entries(&self, node: GraphNode) -> crate::program::Entries {
        match &self.g.defs[node.index()] {
            Def::Op(op) => match **op {
                GraphOp::Spec(OpSpec::Sym(kind)) => kind.entries(),
                _ => crate::program::Entries::None,
            },
            _ => crate::program::Entries::None,
        }
    }

    fn is_essential(&self, cell: GraphNode) -> bool {
        let d = self.d.def(cell);
        matches!(self.g.defs[d.index()], Def::Given(_)) && self.d.essential[d.index()]
    }

    /// A flag that is a constant and set holds the cell for good, as the
    /// program has it: a given value no input writes among them.
    fn joint(&self, node: GraphNode) -> bool {
        matches!(
            &self.g.defs[node.index()],
            Def::Op(op) if matches!(**op, GraphOp::Spec(OpSpec::Vec(crate::program::VecOp::Constrain { .. } | crate::program::VecOp::ChosenPlaces { .. } | crate::program::VecOp::Choose { .. }) | OpSpec::Sym(crate::program::SymKind::OnFunction { .. })))
        )
    }

    fn reach(&self, node: GraphNode, lands: &dyn Fn(GraphNode) -> bool) -> Option<Vec<GraphNode>> {
        let h = self.formula(node)?;
        let inputs: Vec<GraphNode> = self.inputs(node).collect();
        let reach = self
            .engine()
            .borrow()
            .template_reach(h, &|k| lands(inputs[k as usize]));
        Some(reach.into_iter().map(|k| inputs[k as usize]).collect())
    }

    fn first_wins(&self, node: GraphNode) -> bool {
        self.formula(node)
            .is_some_and(|h| self.engine().borrow().template_has_entries(h))
            || matches!(
                &self.g.defs[node.index()],
                Def::Op(op) if matches!(
                    **op,
                    GraphOp::Spec(OpSpec::Sym(
                        crate::program::SymKind::Tuple { .. }
                            | crate::program::SymKind::ListOf { .. }
                            | crate::program::SymKind::LiveList { .. }
                            | crate::program::SymKind::MatrixFit { .. }
                            | crate::program::SymKind::Bracketed { .. }
                            | crate::program::SymKind::Join { writes: true, .. }
                    ))
                )
            )
    }

    fn joins(&self, node: GraphNode) -> bool {
        matches!(
            &self.g.defs[node.index()],
            Def::Op(op) if matches!(**op, GraphOp::Spec(OpSpec::Sym(crate::program::SymKind::ListJoin { writes: true, .. })))
        )
    }

    fn shape_only(&self, node: GraphNode) -> bool {
        matches!(
            &self.g.defs[node.index()],
            Def::Op(op) if matches!(
                **op,
                GraphOp::Spec(OpSpec::Sym(kind)) if kind.shape_only()
            )
        )
    }

    fn first_only(&self, node: GraphNode) -> bool {
        matches!(
            &self.g.defs[node.index()],
            Def::Op(op) if matches!(
                **op,
                GraphOp::Spec(OpSpec::NumberOrMath)
            ) || matches!(
                **op,
                GraphOp::Spec(OpSpec::Sym(kind))
                    if kind.reads_fallback() || kind == crate::program::SymKind::PointInSpace
            )
        )
    }

    fn orders(&self, node: GraphNode) -> bool {
        matches!(
            &self.g.defs[node.index()],
            Def::Op(op) if matches!(
                **op,
                GraphOp::Spec(OpSpec::Sym(crate::program::SymKind::Order { .. }))
            )
        )
    }

    fn held_always(&self, cell: GraphNode) -> bool {
        self.d
            .flags(cell)
            .iter()
            .any(|&f| self.constant(self.d.cell_of(f)).is_some_and(|v| v != 0.0))
    }

    fn held_sometimes(&self, cell: GraphNode) -> bool {
        self.d
            .flags(cell)
            .iter()
            .any(|&f| self.constant(self.d.cell_of(f)).is_none())
    }
}

/// Requests the program cannot land (ADR 0026), once per template
/// element: each interactive prop's cell once, with the first component
/// that names it, in the order the graph lists components ([`TemplateGraph::comps`]).
pub(in crate::compile) fn refuse_warnings(
    g: &TemplateGraph,
    d: &Defined,
    c: CompiledRef<'_>,
) -> std::result::Result<Vec<Diagnostic>, Failure> {
    let mut asked = Vec::new();
    let mut owner: Vec<(usize, usize, usize)> = Vec::new();
    let mut is_asked = vec![false; g.nodes.len()];
    // Inputs on their value bound to a cell another component asked first.
    let mut again: Vec<(GraphNode, usize, usize, usize)> = Vec::new();
    let cells = Cells::new(g, d, c);
    for (ci, comp) in g.comps.iter().enumerate() {
        let (ty, np) = (comp.component_type, comp.n_public as usize);
        // A reader asks nothing of an input disabled for good (ADR 0122).
        let disabled = ty
            .disabled_prop()
            .filter(|&hp| hp < comp.n_ports as usize)
            .is_some_and(|hp| cells.constant(d.cell_of(comp.base.offset(hp))) == Some(1.0));
        if disabled {
            continue;
        }
        // An input on its value, bound to a cell another component asked
        // first (a circle's radius, a graph's bound): asked again for the
        // input, where a binding that can never write is warned (#3178).
        // A point's coordinate the input names itself (`$P.x`) is not: its
        // cases take a held point's coordinate without one
        // (PROPERTIES-1.2). One reached through a math of it is
        // (INHERITANCE-1.2).
        for pi in 0..np {
            let cell = d.cell_of(comp.base.offset(pi));
            if !ty.is_interactive_prop(np, pi) {
                continue;
            }
            if !is_asked[cell.index()] {
                is_asked[cell.index()] = true;
                asked.push(cell);
                owner.push((ci, pi, np));
            } else if on_value(*comp, pi) {
                again.push((cell, ci, pi, np));
            }
        }
    }
    // Asked again for the input unless an input asked it first, or it is a
    // point's coordinate, once a cell; but two inputs the author bound to
    // one cell each have their own finding (#3178).
    if !again.is_empty() {
        let mut first: FxMap<GraphNode, (usize, usize)> = again
            .iter()
            .map(|&(cell, ..)| (cell, (usize::MAX, 0)))
            .collect();
        for (&cell, &(ci, pi, _)) in asked.iter().zip(&owner) {
            if let Some(f) = first.get_mut(&cell)
                && f.0 == usize::MAX
            {
                *f = (ci, pi);
            }
        }
        for (cell, ci, pi, np) in again {
            let Some(&(fc, fp)) = first.get(&cell) else {
                continue;
            };
            // An input asked first on its value is asked again only for
            // another input the author bound to the same cell, by
            // `bindValueTo` or by a reference as its content (#3178): each
            // is warned. Not for another prop of the one asking first, nor
            // for an input bound to nothing (an extend of an input, which
            // shares its cells), nor after what is no input of the
            // author's (a repeat's item).
            let author_bound = |ci: usize| {
                g.comps[ci].component_type.response().is_some()
                    && g.comps[ci].elem.is_some_and(|(t, e)| {
                        let n = c.plans.templates[t.index()].row(e).node;
                        !n.is_none()
                            && (c.dast.attr_peek(n, "bindValueTo").is_some()
                                || c.dast
                                    .children(n)
                                    .iter()
                                    .any(|&k| c.dast.kind(k) == crate::dast::NodeKind::Macro))
                    })
            };
            if fc == usize::MAX
                || fc == ci
                || (is_coordinate(g, (fc, fp)) && names_coordinate(c, g, ci))
                || (on_value(g.comps[fc], fp) && !(author_bound(fc) && author_bound(ci)))
            {
                continue;
            }
            asked.push(cell);
            owner.push((ci, pi, np));
            // Once a cell: the next input on it is the one asked now.
            first.insert(cell, (ci, pi));
        }
    }
    // What an action that says when its write is dropped writes (an
    // `<updateValue>`'s target): asked for whether it can ever land only.
    let n_reader_asked = asked.len();
    let mut shared: Vec<(usize, usize)> = Vec::new();
    for (ci, comp) in g.comps.iter().enumerate() {
        let (ty, np) = (comp.component_type, comp.n_public as usize);
        if !ty.def().flags.warns_when_dropped {
            continue;
        }
        for pi in 0..np {
            let cell = d.cell_of(comp.base.offset(pi));
            if !ty.is_action_prop(np, pi) {
                continue;
            }
            if !is_asked[cell.index()] {
                is_asked[cell.index()] = true;
                asked.push(cell);
                owner.push((ci, pi, np));
            } else if let Some(at) = asked[..n_reader_asked].iter().position(|&c| c == cell) {
                // A cell a reader asks already (an input bound to the
                // target): the action takes the reader's finding.
                shared.push((at, ci));
            }
        }
    }
    let mut findings = refuse::analyze(&cells, &asked);
    let constant = |cell: GraphNode| {
        cells.producer(cell).is_none()
            && !cells.is_essential(cell)
            && matches!(*cells.def(cell), Def::Const(_))
    };
    let in_iteration = |cell: GraphNode, action: usize| {
        g.comps.iter().enumerate().any(|(ci, comp)| {
            ci != action
                && !comp.base.is_none()
                && comp.elem.is_some_and(|(t, _)| t.index() != 0)
                && (0..comp.n_public as usize).any(|pi| d.cell_of(comp.base.offset(pi)) == cell)
        })
    };
    // A constant a sequence generates.
    let generated = |cell: GraphNode| {
        // A number read as math is that number.
        let cell = match cells.producer(cell) {
            Some(p)
                if matches!(
                    cells.def(cell),
                    Def::Op(op) if matches!(**op, GraphOp::Spec(OpSpec::Sym(crate::program::SymKind::NumberAsMath { writes: true, .. })))
                ) =>
            {
                cells.inputs(p).next().unwrap_or(cell)
            }
            _ => cell,
        };
        constant(cell)
            && cells.constant(cell).is_some_and(|v| !v.is_nan())
            && g.comps.iter().any(|comp| {
                comp.component_type.def().flags.generated
                    && !comp.base.is_none()
                    && (0..comp.n_ports as usize).any(|pi| d.cell_of(comp.base.offset(pi)) == cell)
            })
    };
    // An input bound to a constant a repeat's iteration holds (its index)
    // or a sequence does: neither computed nor a value a request may write, so no request on it lands (INTERACTION-1.1, INHERITANCE-1.6,
    // #3178). The analysis finds nothing there, as for an action's unused
    // slot, which is not asked.
    {
        // The findings come in the order of `asked`, at most one each, and
        // a cell may be asked twice: walked beside it, with a finding
        // added in its place where the rule below gives one.
        let mut merged = Vec::with_capacity(findings.len());
        let mut next = findings.into_iter().peekable();
        for (at, &cell) in asked.iter().enumerate() {
            if next.peek().is_some_and(|(c, _)| *c == cell) {
                merged.extend(next.next());
                continue;
            }
            if at >= n_reader_asked {
                continue;
            }
            let comp = g.comps[owner[at].0];
            let bound = (comp.elem).is_some_and(|(t, e)| {
                bound_by_author(c.dast, c.plans.templates[t.index()].row(e).node)
            });
            // A text that is a list takes all of a new value or none
            // (INTERACTION-1.7): one item held refuses it.
            let list_held = cells.producer(cell).is_some_and(|p| {
                matches!(&g.defs[p.index()], Def::Op(op) if matches!(**op,
                    GraphOp::Spec(OpSpec::Sym(crate::program::SymKind::Join { writes: true, .. }))))
                    && cells
                        .inputs(p)
                        .any(|x| refuse::Graph::held_always(&cells, x))
            });
            if bound && on_value(comp, owner[at].1) && list_held {
                merged.push((cell, Finding::Nowhere));
                continue;
            }
            if bound
                && on_value(comp, owner[at].1)
                && cells.producer(cell).is_none()
                && !cells.is_essential(cell)
                && matches!(*cells.def(cell), Def::Const(v) if v.get().is_some_and(|v| !v.is_nan()))
                && (comp.elem.is_some_and(|(t, _)| t.index() != 0)
                    || generated(cell)
                    || in_iteration(cell, usize::MAX))
            {
                merged.push((cell, Finding::Nowhere));
            }
        }
        findings = merged;
        let found: crate::fx::HashSet<GraphNode> = findings.iter().map(|(c, _)| *c).collect();
        let mut extra = Vec::new();
        // A list written whole takes all of its new value or none
        // (ACTIONS-1.4): one entry that never takes a write refuses it. A
        // sequence's own value never does, whole or an entry (`$s[2]`).
        let mut never = Vec::new();
        for &cell in &asked[n_reader_asked..] {
            let whole = matches!(
                cells.def(cell),
                Def::Op(op) if matches!(**op, GraphOp::Spec(OpSpec::Sym(crate::program::SymKind::ListOf { .. })))
            );
            let entries: Vec<GraphNode> = match cells.producer(cell) {
                Some(p) if whole => cells.inputs(p).collect(),
                _ => Vec::from([cell]),
            };
            let held = whole
                && refuse::analyze(&cells, &entries).iter().any(|(_, f)| {
                    matches!(f, Finding::Nowhere | Finding::Unwritable { drops: true })
                });
            if held || entries.iter().any(|&e| generated(e)) {
                never.push(cell);
            }
        }
        // An action every cell of whose target is a constant, one at least
        // a value of an element in a repeat's iteration (its index,
        // `$r[2].i`): no request on it lands, and the analysis finds
        // nothing, as for an unused slot (#4120, INHERITANCE-2.3,
        // ACTIONS-1.2). A constant outside an iteration (a number written
        // as `2+3`) is left to the click.
        let mut at = n_reader_asked;
        while at < asked.len() {
            let ci = owner[at].0;
            let end = (at..asked.len())
                .find(|&k| owner[k].0 != ci)
                .unwrap_or(asked.len());
            let mine = &asked[at..end];
            if mine.iter().all(|&c| constant(c) && !found.contains(&c))
                && let Some(&cell) = mine
                    .iter()
                    .find(|&&c| matches!(*cells.def(c), Def::Const(v) if v.get().is_some_and(|v| !v.is_nan())))
                && in_iteration(cell, ci)
            {
                extra.push((cell, Finding::Nowhere));
            }
            at = end;
        }
        // The same for one a scalar operator computes from such constants
        // alone (a `<repeatForSequence>`'s value, `$s[2]`): the analysis
        // finds it computed with no cell to write (#4120, INHERITANCE-2.3).
        fn from_constants(cells: &Cells<'_>, cell: GraphNode, depth: u32) -> bool {
            match cells.producer(cell) {
                None => cells.constant(cell).is_some_and(|v| !v.is_nan()),
                Some(p) => {
                    depth > 0
                        && matches!(cells.kind(p), RefuseKind::Scalar)
                        && cells.inputs(p).all(|c| from_constants(cells, c, depth - 1))
                }
            }
        }
        // A reader bound to one (an input bound to a repeatForSequence's
        // value) is warned the same (INHERITANCE-2.3, #3178).
        for (cell, finding) in &mut findings {
            if matches!(finding, Finding::Unwritable { drops: false })
                && let Some(at) = asked.iter().position(|c| c == cell)
                && if at < n_reader_asked {
                    generated_value(&cells, &generated, *cell, 16)
                        || (cells
                            .producer(*cell)
                            .is_some_and(|p| cells.kind(p) == RefuseKind::Scalar)
                            && never_changes(&cells, *cell)
                            && in_iteration(*cell, usize::MAX))
                } else {
                    from_constants(&cells, *cell, 8) && in_iteration(*cell, owner[at].0)
                }
            {
                *finding = Finding::Nowhere;
            }
        }
        for cell in never {
            match findings.iter_mut().rev().find(|(c, _)| *c == cell) {
                Some((_, f)) => *f = Finding::Nowhere,
                None if extra.iter().all(|&(c, _)| c != cell) => {
                    extra.push((cell, Finding::Nowhere));
                }
                None => {}
            }
        }
        if !extra.is_empty() {
            // Each finding by its place in `asked`, a cell asked twice at
            // each place: the findings walked beside it, the actions'
            // added ones (asked once each, after the readers') at theirs.
            let mut placed: Vec<(usize, GraphNode, Finding<GraphNode>)> =
                Vec::with_capacity(findings.len() + extra.len());
            let mut at = 0;
            for (cell, finding) in findings.drain(..) {
                while asked[at] != cell {
                    at += 1;
                }
                placed.push((at, cell, finding));
                at += 1;
            }
            for (cell, finding) in extra {
                let at = n_reader_asked
                    + asked[n_reader_asked..]
                        .iter()
                        .position(|&c| c == cell)
                        .expect("an action's cell is asked");
                placed.push((at, cell, finding));
            }
            placed.order_by_key(|&(at, ..)| at);
            findings = placed.into_iter().map(|(_, cell, f)| (cell, f)).collect();
        }
    }
    // An action whose target a reader asks already, which can never take
    // a write: an error at load, as below (#4120).
    for &(at, ci) in &shared {
        let comp = g.comps[ci];
        let ty = comp.component_type;
        let certain = findings.iter().any(|(c, f)| {
            *c == asked[at] && matches!(f, Finding::Nowhere | Finding::Unwritable { drops: true })
        });
        let own_hold = [0, 1].iter().any(|&k| {
            ty.hold_prop(k)
                .filter(|&hp| hp < comp.n_public as usize && !comp.base.is_none())
                .is_some_and(|hp| {
                    cells
                        .constant(d.cell_of(comp.base.offset(hp)))
                        .is_some_and(|v| v != 0.0)
                })
        });
        let node = comp.elem.and_then(|(t, e)| {
            Some(c.plans.templates[t.index()].row(e).node).filter(|n| !n.is_none())
        });
        if certain && !own_hold && node.is_some() {
            return Err(Failure {
                error: Error::ActionNeverActs {
                    tag: ty.tag().to_string(),
                    target: target_written(c, node),
                },
                node,
            });
        }
    }
    // The findings come in the order of `asked`.
    let mut at = 0;
    let mut warnings = Vec::with_capacity(findings.len());
    for (cell, finding) in findings {
        while asked[at] != cell {
            at += 1;
        }
        let (ci, pi, _) = owner[at];
        let comp = g.comps[ci];
        let ty = comp.component_type;
        let by_action = at >= n_reader_asked;
        // A cell asked again (for an input) has its own finding next.
        at += 1;
        // Held by its own `fixed` or `fixLocation`, written on it or on a
        // container around it: the author's choice.
        let own_hold = [0, 1].iter().any(|&k| {
            ty.hold_prop(k)
                .filter(|&hp| hp < comp.n_public as usize && !comp.base.is_none())
                .is_some_and(|hp| {
                    cells
                        .constant(d.cell_of(comp.base.offset(hp)))
                        .is_some_and(|v| v != 0.0)
                })
        });
        // An action whose target can never take a write, as the DoenetML
        // alone shows: an error at load, boxing the action (#4120,
        // ACTIONS-1.2), where that is certain: an operator on the way has
        // no inverse (a comparison), or it is made of several pieces
        // (`$w.latex` of `<m>y $k</m>`), or a constant flag holds everything it
        // reaches (`fixed`, a repeat's generated values). A target computed
        // with no inverse this core knows (a line's equation, #4102) is
        // the warning its press gives.
        if by_action {
            let unfilled = unfilled(g, &cells, cell, 8);
            if matches!(finding, Finding::Nowhere | Finding::Unwritable { .. })
                && !own_hold
                && !unfilled
            {
                let node = comp.elem.and_then(|(t, e)| {
                    Some(c.plans.templates[t.index()].row(e).node).filter(|n| !n.is_none())
                });
                let certain = matches!(
                    finding,
                    Finding::Unwritable { drops: true } | Finding::Nowhere
                )
                    // Made of several pieces, text or values beside each
                    // other, which no value is split back into.
                    || (cells.producer(cell))
                        .is_some_and(|p| from_several(&cells, &g.defs[p.index()]));
                if certain && node.is_some() {
                    return Err(Failure {
                        error: Error::ActionNeverActs {
                            tag: ty.tag().to_string(),
                            target: target_written(c, node),
                        },
                        node,
                    });
                }
                let warning = Diagnostic::warning(
                    "doenet-w0223",
                    node,
                    format!(
                        "this <{}> changes nothing: its target can never take a change (it is fixed, or computed with no way back, as a <sort>'s values are)",
                        ty.tag()
                    ),
                );
                if !warnings.contains(&warning) {
                    warnings.push(warning);
                }
            }
            continue;
        }
        let (who, node) = match comp.elem {
            Some((t, e)) => {
                let row = c.plans.templates[t.index()].row(e);
                let who = match row.name {
                    StrId::NONE => format!("<{}>", ty.tag()),
                    s => c.dast.strings.get(s).trim().to_string(),
                };
                (who, Some(row.node).filter(|n| !n.is_none()))
            }
            None => (format!("<{}>", ty.tag()), None),
        };
        // A choice input's place chosen: what its binding writes
        // (choiceInput.bind), warned at its `bindValueTo`.
        let on_index = matches!(
            ty.response(),
            Some(crate::components::ResponseKind::Index(i)) if i == pi
        );
        // Only an input is bound by the author to what it changes (#3178).
        // One held by its own `fixed` or `fixLocation`, written on it or
        // on a container around it, or written `disabled`, takes nothing a
        // reader enters by the author's choice: no warning.
        // A binding that can never write: nothing it reaches takes a
        // change, or it is computed with no way back (a power, a
        // comparison). Warned at an input only (#3178); a drag through
        // such a value is ordinary (a coordinate written as a formula).
        // An input's value an operator computes from several values with
        // no way back to any (the max or min of several, a text of several
        // pieces), one an angle's points measure, a formula with nothing in
        // it that can change, or a value a repeat generates over a sequence,
        // can never land either: warned the same (INTERACTION-1.1,
        // INTERACTION-2.2, INHERITANCE-2.3, #3178). A setting read back, or
        // a list's entry computed for it, is undone with nothing said.
        let bound = node.is_some_and(|n| bound_by_author(c.dast, n));
        let finding = match finding {
            Finding::Unwritable { drops: false }
                if (ty.response().is_some() || binds(ty, pi))
                    && bound
                    && !on_index
                    && cells.producer(cell).is_some_and(|p| {
                        let def = &g.defs[p.index()];
                        // The number of a math made of several: a list
                        // input's value over a `<collect>`'s list (#3178).
                        // The tag a component is written as, and a style's
                        // words, are no reader's to change (PROPERTIES-2.3).
                        // Nor a formula with nothing in it that can change
                        // (one of an empty list).
                        from_several(&cells, def)
                            || takes_no_change(&cells, cell)
                            || measured(&cells, cell, 8)
                            || matches!(def, Def::Op(op) if matches!(**op,
                                GraphOp::Spec(OpSpec::Sym(crate::program::SymKind::StyleText { .. }))))
                            || matches!(def, Def::Op(op) if matches!(**op,
                                GraphOp::Spec(OpSpec::Sym(crate::program::SymKind::Evaluate)))
                                && op.inputs().len() == 1
                                && cells
                                    .producer(d.cell_of(op.inputs()[0]))
                                    .is_some_and(|q| from_several(&cells, &g.defs[q.index()])))
                    }) =>
            {
                Finding::Unwritable { drops: true }
            }
            finding => finding,
        };
        if matches!(
            finding,
            Finding::Nowhere | Finding::Unwritable { drops: true }
        ) {
            let disabled = node.is_some_and(|n| {
                c.dast.attr_peek(n, "disabled").is_some_and(|a| {
                    c.dast
                        .attr_children(a)
                        .iter()
                        .all(|&k| !c.dast.str(k).trim().eq_ignore_ascii_case("false"))
                })
            });
            // On its value only: what the binding writes.
            let on_value = ty
                .default_prop()
                .is_some_and(|name| comp.prop_name(pi).as_deref() == Some(name));
            // A type whose value aliases its binding (a slider), bound by
            // the author: what it writes through any of its props.
            let input = match ty.response() {
                Some(_) => on_value || on_index,
                None => bound && (0..comp.n_public as usize).any(|k| binds(ty, k)),
            };
            if !input || own_hold || disabled {
                continue;
            }
        }
        // A line its equation gives is drawn as written, and a drag it
        // can't take is undone as any a constraint refuses is: nothing the
        // author wrote is a place the warning could name (#5795).
        if matches!(finding, Finding::Twice { .. })
            && node.is_some_and(|n| c.dast.attr_peek(n, "equation").is_some())
        {
            continue;
        }
        // One warning an element: its value and its expression reach the
        // same source the same way (INTERACTION-1.1).
        if matches!(finding, Finding::Twice { .. })
            && warnings
                .iter()
                .any(|w| w.node == node && w.code == "cells-request-reaches-its-source-twice")
        {
            continue;
        }
        let prop = match comp.prop_name(pi) {
            Some(name) => format!("{who}.{name}"),
            None => who.clone(),
        };
        warnings.push(match finding {
            Finding::Twice { source } => {
                let source = slot_label(g, c, d.def(source));
                Diagnostic {
                    args: crate::diagnostics::texts(vec![
                        ("property", prop.clone()),
                        ("source", source.clone()),
                    ]),
                    ..Diagnostic::warning(
                        "cells-request-reaches-its-source-twice",
                        node,
                        format!(
                            "a request on '{prop}' is refused: the value it would write, '{source}', reaches it along more than one path, so the request could not land where it asks"
                        ),
                    )
                }
            }
            Finding::Nowhere | Finding::Unwritable { drops: true } => {
                // The reference the element is bound to, as written, which
                // the message quotes.
                // Its `bindValueTo`, else the reference that is its content.
                let mut args = vec![("property", prop.clone()), ("component", who.clone())];
                let quoted = node
                    .and_then(|n| {
                        let d = c.dast;
                        let bound = d.attr_peek(n, "bindValueTo").map(|a| d.attr_children(a));
                        bound
                            .unwrap_or(d.children(n))
                            .iter()
                            .copied()
                            .find(|&k| d.kind(k) == crate::dast::NodeKind::Macro)
                    })
                    .map(|m| {
                        let written = c.dast.macro_written(m);
                        args.push(("reference", format!("${written}")));
                        match written_as(c.dast, &written) {
                            Some(text) => {
                                args.push(("bound", "computed".to_string()));
                                args.push(("text", text.clone()));
                                format!("`${written}`, written as `{text}`, ")
                            }
                            None => {
                                args.push(("bound", "reference".to_string()));
                                format!("`${written}` ")
                            }
                        }
                    })
                    .unwrap_or_else(|| {
                        args.push(("bound", "other".to_string()));
                        String::new()
                    });
                let mut warning = Diagnostic::warning(
                    "cells-request-lands-nowhere",
                    node,
                    format!(
                        "a change to '{prop}' can never land: what it is bound to, {quoted}reaches only values that are fixed or computed with no way back (a power, a comparison), so a change is undone; to change the value, bind to something that can change, and to only show it, make '{who}' disabled or fixed"
                    ),
                );
                warning.args = crate::diagnostics::texts(args);
                // Marked at the binding where it is one the value can never
                // take: an index, or an answer's response, which only a
                // submission writes (answer.current-response).
                let binding = node.and_then(|n| c.dast.attr_peek(n, "bindValueTo"));
                if binding.is_some_and(|a| {
                    on_index
                        || (c.dast.attr_children(a).iter())
                            .any(|m| c.plans.responses_shown.contains(m))
                }) {
                    warning.attribute = Some("bindValueTo".to_string());
                }
                warning
            }
            // Nothing written and nothing dropped: no inverse to report.
            Finding::Unwritable { drops: false } => continue,
        });
    }
    // An action whose write reaches what a flag that can change holds
    // (`fixed="$b"`, on the target, around it or on what it is made of):
    // refused while it holds, which a reader decides. An info at load,
    // there for good (#5179, ACTIONS-1.4).
    for comp in &g.comps {
        let (ty, np) = (comp.component_type, comp.n_public as usize);
        if !ty.def().flags.warns_when_dropped || comp.base.is_none() {
            continue;
        }
        let Some(node) = comp.elem.and_then(|(t, e)| {
            Some(c.plans.templates[t.index()].row(e).node).filter(|n| !n.is_none())
        }) else {
            continue;
        };
        let said = |w: &Diagnostic| w.node == Some(node);
        if warnings.iter().any(said) {
            continue;
        }
        let held = (0..np).any(|pi| {
            ty.is_action_prop(np, pi)
                && refuse::may_be_held(&cells, d.cell_of(comp.base.offset(pi)))
        });
        if held {
            // What it names, and why (DIAGNOSTICS-2.3, #4101).
            let target = target_written(c, Some(node))
                .map_or_else(|| "its target".into(), |t| format!("its target, `{t}`,"));
            warnings.push(Diagnostic::info(
                "doenet-w0223",
                Some(node),
                format!(
                    "this <{}> changes nothing while {target} or what it is made of is `fixed`, which a value that can change decides",
                    ty.tag()
                ),
            ));
        }
    }
    // An input the author binds (`bindValueTo`, or a reference alone as
    // its content) to a bound or a scale of a graph whose `fixAxes` is read
    // from a value that can change (`fixAxes="$b"`): what a reader enters
    // snaps back while it holds, which a reader decides. An info at the
    // input, at load, there for good (graph.fix-axes, DIAGNOSTICS-2.9,
    // #5180). Not on one `disabled` or held itself.
    const BOUNDS: [&str; 6] = ["xMin", "xMax", "yMin", "yMax", "xScale", "yScale"];
    let dast = c.dast;
    for comp in &g.comps {
        let ty = comp.component_type;
        if ty.response().is_none() || comp.base.is_none() {
            continue;
        }
        let Some(node) = comp.elem.and_then(|(t, e)| {
            Some(c.plans.templates[t.index()].row(e).node).filter(|n| !n.is_none())
        }) else {
            continue;
        };
        if warnings.iter().any(|w| w.node == Some(node)) {
            continue;
        }
        let bound: Vec<NodeId> = match dast.attr_peek(node, "bindValueTo") {
            Some(a) => dast.attr_children(a).to_vec(),
            None => dast.children(node).to_vec(),
        };
        let bound: Vec<NodeId> = bound
            .into_iter()
            .filter(|&k| {
                !(dast.kind(k) == crate::dast::NodeKind::Text && dast.str(k).trim().is_empty())
            })
            .collect();
        let &[m] = &bound[..] else { continue };
        if dast.kind(m) != crate::dast::NodeKind::Macro || dast.macro_has_index(m) {
            continue;
        }
        let &[name, prop] = dast.macro_path(m) else {
            continue;
        };
        let (name, prop) = (dast.strings.get(name).trim(), dast.strings.get(prop).trim());
        if !BOUNDS.iter().any(|b| b.eq_ignore_ascii_case(prop)) {
            continue;
        }
        let named = |x: NodeId| {
            dast.kind(x) == crate::dast::NodeKind::Element
                && dast.attr_peek(x, "name").is_some_and(|a| {
                    matches!(dast.attr_children(a), &[k]
                        if dast.kind(k) == crate::dast::NodeKind::Text && dast.str(k).trim() == name)
                })
        };
        let mut found = NodeId::below(dast.len()).filter(|&x| named(x));
        let (Some(graph), None) = (found.next(), found.next()) else {
            continue;
        };
        let reads = |n: NodeId, attr: &str| {
            dast.attr_peek(n, attr).is_some_and(|a| {
                dast.attr_children(a)
                    .iter()
                    .any(|&k| dast.kind(k) == crate::dast::NodeKind::Macro)
            })
        };
        let set = |n: NodeId, attr: &str| {
            dast.attr_peek(n, attr).is_some_and(|a| {
                dast.attr_children(a)
                    .iter()
                    .all(|&k| !dast.str(k).trim().eq_ignore_ascii_case("false"))
            })
        };
        if dast.str(graph) != "graph"
            || !reads(graph, "fixAxes")
            || ["disabled", "fixed", "fixLocation"]
                .iter()
                .any(|a| set(node, a))
        {
            continue;
        }
        warnings.push(Diagnostic::info(
            "cells-input-may-be-held",
            Some(node),
            "This input changes nothing while the graph's `fixAxes` holds what it is bound to, which a value that can change decides: what a reader enters then snaps back.".to_string(),
        ));
    }
    Ok(warnings)
}

/// Whether an input bound to `cell`, which no inverse writes, is bound to a
/// value the DoenetML generates, whatever its parameters are read from
/// (INTERACTION-1.1, INHERITANCE-2.3, #3178): a constant that is one
/// (`constant`), an entry of a sequence or a value drawn, its letters or its
/// number, or scalar arithmetic over one and what nothing changes (a
/// slider's place on its scale), up to `depth` operators deep.
fn generated_value(
    cells: &Cells<'_>,
    constant: &dyn Fn(GraphNode) -> bool,
    cell: GraphNode,
    depth: u32,
) -> bool {
    use crate::program::SymKind;
    let Some(p) = cells.producer(cell) else {
        return constant(cell);
    };
    let Def::Op(op) = &cells.g.defs[p.index()] else {
        return false;
    };
    if depth == 0 {
        return false;
    }
    let of = |c: GraphNode| generated_value(cells, constant, c, depth - 1);
    match **op {
        GraphOp::Spec(
            OpSpec::Vec(
                VecOp::SequenceEntry { .. } | VecOp::SequencePick { .. } | VecOp::Draws { .. },
            )
            | OpSpec::Sym(SymKind::SequenceTerm | SymKind::SequenceTermsLeft { .. }),
        ) => true,
        // Only a sequence of letters has them.
        GraphOp::Spec(OpSpec::Sym(SymKind::Letters)) => {
            (cells.inputs(p).next()).is_some_and(|c| cells.constant(c).is_none_or(|v| !v.is_nan()))
        }
        GraphOp::Spec(OpSpec::Sym(SymKind::Evaluate)) => cells.inputs(p).next().is_some_and(of),
        _ => {
            let mut any = false;
            matches!(cells.kind(p), RefuseKind::Scalar)
                && cells.inputs(p).all(|c| {
                    let generated = of(c);
                    any |= generated;
                    generated || never_changes(cells, c)
                })
                && any
        }
    }
}

/// Whether nothing a reader or an action writes reaches `cell`.
fn never_changes(cells: &Cells<'_>, cell: GraphNode) -> bool {
    let mut seen = crate::fx::HashSet::default();
    let mut left = Vec::from([cell]);
    while let Some(cell) = left.pop() {
        if !seen.insert(cell) {
            continue;
        }
        match cells.producer(cell) {
            Some(p) => left.extend(cells.inputs(p)),
            None if cells.is_essential(cell) => return false,
            None => {}
        }
    }
    true
}

/// Whether `cell` is the measure of an angle its points give, in radians or
/// degrees, which writes no point.
fn measured(cells: &Cells<'_>, cell: GraphNode, depth: u32) -> bool {
    use crate::program::VecOp;
    let Some(p) = cells.producer(cell).filter(|_| depth > 0) else {
        return false;
    };
    if matches!(&cells.g.defs[p.index()], Def::Op(op) if matches!(**op,
        GraphOp::Spec(OpSpec::Vec(VecOp::AngleAt { .. }))))
    {
        return true;
    }
    let mut of = cells.inputs(p).filter(|&c| cells.constant(c).is_none());
    (of.next()).is_some_and(|c| of.next().is_none() && measured(cells, c, depth - 1))
}

/// Whether the formula of `cell` is a math with nothing in it a change may
/// write.
fn takes_no_change(cells: &Cells<'_>, cell: GraphNode) -> bool {
    let formula = |c: GraphNode| {
        let p = cells.producer(c)?;
        matches!(&cells.g.defs[p.index()], Def::Op(op) if matches!(**op, GraphOp::Template(_)))
            .then_some(c)
    };
    // An input's own value is its expression's number.
    let of = |c| cells.producer(c).and_then(|p| cells.inputs(p).next());
    formula(cell)
        .or_else(|| of(cell).and_then(formula))
        .is_some_and(|c| never_changes(cells, c))
}

/// The target of `action` as the author wrote it (`$l`), for its error.
fn target_written(c: CompiledRef<'_>, action: Option<NodeId>) -> Option<String> {
    let target = c.dast.attr_peek(action?, "target")?;
    c.dast
        .attr_children(target)
        .iter()
        .find(|&&n| c.dast.kind(n) == crate::dast::NodeKind::Macro)
        .map(|&n| format!("${}", c.dast.macro_written(n)))
}

/// Whether prop `pi` of `comp` is what an input binds: an input's value
/// (its default prop), or a prop that aliases its binding (a slider's).
fn on_value(comp: GraphComp, pi: usize) -> bool {
    let ty = comp.component_type;
    match ty.response() {
        Some(_) => ty
            .default_prop()
            .is_some_and(|name| comp.prop_name(pi).as_deref() == Some(name)),
        None => binds(ty, pi),
    }
}

/// Whether component `ci` of `g` names a coordinate in the reference it is
/// bound to (`$P.x`), or is bound by no reference of the author's.
fn names_coordinate(c: CompiledRef<'_>, g: &TemplateGraph, ci: usize) -> bool {
    let Some((t, e)) = g.comps[ci].elem else {
        return true;
    };
    let n = c.plans.templates[t.index()].row(e).node;
    if n.is_none() {
        return true;
    }
    let d = c.dast;
    let nodes = match d.attr_peek(n, "bindValueTo") {
        Some(a) => d.attr_children(a),
        None => d.children(n),
    };
    nodes
        .iter()
        .find(|&&k| d.kind(k) == crate::dast::NodeKind::Macro)
        .is_none_or(|&m| {
            let written = d.macro_written(m);
            [".x", ".y", ".z"].iter().any(|p| written.ends_with(p))
        })
}

/// Whether `(ci, pi)`, a component and its prop, is a point's coordinate
/// (`x`, `y`, `z`).
fn is_coordinate(g: &TemplateGraph, (ci, pi): (usize, usize)) -> bool {
    g.comps
        .get(ci)
        .is_some_and(|comp| matches!(comp.prop_name(pi).as_deref(), Some("x" | "y" | "z")))
}

/// Whether prop `pi` of type `ty` aliases what the author binds it to
/// (a `bindValueTo`, or a reference as its content): an input's value, a
/// slider's.
fn binds(ty: crate::components::ComponentType, pi: usize) -> bool {
    ty.prop_defs().get(pi).is_some_and(|d| d.bind.is_some())
}

/// Whether `n` is what an index chooses among an action's slots no target
/// fills, each a blank constant (`<updateValue extend="$r[$i].u"/>`), up to
/// `depth` choices deep.
fn unfilled(g: &TemplateGraph, cells: &Cells<'_>, n: GraphNode, depth: u32) -> bool {
    let Some(p) = cells.producer(n) else {
        return false;
    };
    let chosen = matches!(&g.defs[p.index()], Def::Op(op)
        if matches!(**op, GraphOp::Spec(OpSpec::Vec(VecOp::Choose { .. }))));
    chosen
        && depth > 0
        && cells.inputs(p).skip(1).all(|n| match cells.producer(n) {
            None => cells.constant(n).is_some_and(f64::is_nan),
            Some(_) => unfilled(g, cells, n, depth - 1),
        })
}

/// Whether `node`, through each operator that writes one input (a number's
/// text to its number), is a constant or what has no way back.
fn no_way_back(cells: &Cells<'_>, node: GraphNode) -> bool {
    let mut at = cells.d.cell_of(node);
    for _ in 0..64 {
        if cells.constant(at).is_some() {
            return true;
        }
        let Some(p) = cells.producer(at) else {
            return false;
        };
        let writes = cells.writes(p);
        if writes == 0 {
            return true;
        }
        if writes.count_ones() != 1 {
            return false;
        }
        match cells.inputs(p).nth(writes.trailing_zeros() as usize) {
            Some(input) => at = input,
            None => return false,
        }
    }
    false
}

/// Whether `def` computes one value from several with no way back to any:
/// the max or min of several values, a text joined from several pieces, or
/// the value a repeat's iteration takes from a generated sequence, whose
/// entries are all constants (#3178).
fn from_several(cells: &Cells<'_>, def: &Def) -> bool {
    use crate::program::{Reduction, SymKind, VecOp};
    let Def::Op(op) = def else {
        return false;
    };
    match **op {
        GraphOp::Spec(OpSpec::Vec(VecOp::Reduce {
            op: Reduction::Max | Reduction::Min,
            n,
        })) => n >= 2,
        GraphOp::Spec(OpSpec::Sym(SymKind::JoinWith { n, .. })) => n >= 2,
        // A value an iteration takes from a generated sequence: every
        // entry the choose picks among a constant. One from literal text
        // (`for="1 2"`) or a selection takes a change through its entry.
        GraphOp::Spec(OpSpec::Vec(VecOp::Choose { .. } | VecOp::ChooseY { .. })) => op
            .inputs()
            .iter()
            .skip(1)
            .all(|&s| cells.constant(cells.d.cell_of(s)).is_some()),
        // A list joined from constants alone, a `<sequence>`'s values, which
        // a list input bound to it can never write (INTERACTION-1.7,
        // #3178).
        // A `fixed="false"` sequence's entries are given values: no
        // warning (INTERACTION-1.7).
        GraphOp::Spec(OpSpec::Sym(SymKind::ListJoin { .. })) => op
            .inputs()
            .iter()
            .all(|&s| matches!(*cells.def(cells.d.cell_of(s)), Def::Const(v) if v.get().is_some())),
        // A text that is one list of what takes no change, a `<sequence>`
        // (text.change).
        GraphOp::Spec(OpSpec::Sym(SymKind::Join { writes: true, .. })) => {
            op.inputs().iter().all(|&s| no_way_back(cells, s))
        }
        // A list of the maths a `<collect>` gathers, which no write
        // reaches as a whole (#3178).
        GraphOp::Spec(OpSpec::Sym(SymKind::ListOfMath | SymKind::ListOfShown)) => true,
        _ => false,
    }
}

/// Whether the author binds input `n` to a value: by `bindValueTo`, or by
/// its content, a reference or a value's tag (`<mathInput><math>$a +
/// x</math></mathInput>`).
fn bound_by_author(d: &crate::dast::Dast, n: NodeId) -> bool {
    use crate::dast::NodeKind;
    !n.is_none()
        && (d.attr_peek(n, "bindValueTo").is_some()
            || d.children(n).iter().any(|&k| match d.kind(k) {
                NodeKind::Macro => true,
                NodeKind::Element => crate::components::ComponentType::from_tag(d.str(k))
                    .is_some_and(|ty| ty.def().extend_value.is_some()),
                _ => false,
            }))
}

/// The type of the component whose ports hold node `n`, if any.
pub(super) fn slot_owner(
    g: &TemplateGraph,
    n: GraphNode,
) -> Option<crate::components::ComponentType> {
    g.comps
        .iter()
        .find(|comp| {
            !comp.base.is_none()
                && comp.base.index() <= n.index()
                && n.index() < comp.base.index() + comp.n_ports as usize
        })
        .map(|comp| comp.component_type)
}

/// How node `n` is named in a warning or an error: its component, by
/// name or by its tag and position in [`TemplateGraph::comps`], and its
/// prop.
pub(super) fn slot_label(g: &TemplateGraph, c: CompiledRef<'_>, n: GraphNode) -> String {
    let owner = g.comps.iter().enumerate().find(|(_, comp)| {
        !comp.base.is_none()
            && comp.base.index() <= n.index()
            && n.index() < comp.base.index() + comp.n_ports as usize
    });
    let Some((ci, comp)) = owner else {
        return format!("(anonymous slot {n})");
    };
    let pi = n.index() - comp.base.index();
    let name = comp
        .elem
        .and_then(|(t, e)| match c.plans.templates[t.index()].row(e).name {
            StrId::NONE => None,
            s => Some(c.dast.strings.get(s).trim().to_string()),
        });
    let owner = name.unwrap_or_else(|| format!("<{}>#{ci}", comp.component_type.tag()));
    match comp.prop_name(pi) {
        Some(name) => format!("{owner}.{name}"),
        None => format!("{owner}.(hidden slot {pi})"),
    }
}

/// The `<math>` elements written in the DoenetML whose value a reader or
/// an action can write: content written in place that an input or an
/// action writes to is a value that can change, so a condition from it is
/// an info, not a warning (DIAGNOSTICS-2.2, #3509).
pub(crate) fn written_maths(
    g: &TemplateGraph,
    d: &Defined,
    c: CompiledRef<'_>,
) -> crate::fx::HashSet<crate::dast::NodeId> {
    let cells = Cells::new(g, d, c);
    let mut written = crate::fx::HashSet::default();
    for comp in &g.comps {
        let ty = comp.component_type;
        let Some((t, e)) = comp.elem else { continue };
        if !ty.def().flags.warns_at_dangling_operator || comp.base.is_none() {
            continue;
        }
        let node = c.plans.templates[t.index()].row(e).node;
        if node.is_none() {
            continue;
        }
        // Its expression, which a write lands on.
        let value =
            (0..comp.n_public as usize).find(|&pi| comp.prop_name(pi).as_deref() == Some("expr"));
        if let Some(pi) = value
            && cells.is_essential(d.cell_of(comp.base.offset(pi)))
        {
            written.insert(node);
        }
    }
    written
}

/// Each `<collect>` of numbers among whose maths is one a reader can make a
/// number, or no number any more, so that it gathers others: an info at its
/// `componentType`, at load (VALUES-1.8, DIAGNOSTICS-2.9). A math made of
/// numbers alone, whatever they are, is none of these.
pub(in crate::compile) fn numbers_a_reader_makes(
    g: &TemplateGraph,
    d: &Defined,
    c: CompiledRef<'_>,
) -> Vec<Diagnostic> {
    // A given value that holds a math, which something a reader does sets.
    let entered = |n: GraphNode| {
        let node = &g.nodes[n.index()];
        let NodeKind::Port { elem, port } = node.kind else {
            return false;
        };
        let tpl = &c.plans.templates[node.template.index()];
        let reserved =
            (tpl.plan(elem).props.len()).max(tpl.row(elem).component_type.prop_defs().len());
        d.essential[n.index()]
            && (port as usize) < reserved
            && c.plans.port_type(
                node.template.index(),
                tpl.sealed.elems[elem.index()]
                    .slot_off
                    .offset(port as usize),
            ) == PortType::Math
    };
    let mut told = crate::fx::HashSet::default();
    let mut found = Vec::new();
    for &(collect, value) in &g.maybe_numbers {
        if collect.is_none()
            || told.contains(&collect)
            || c.dast.attr_peek(collect, "componentType").is_none()
        {
            continue;
        }
        let (mut seen, mut stack) = (crate::fx::HashSet::default(), vec![value]);
        while let Some(n) = stack.pop() {
            if !seen.insert(n) {
                continue;
            }
            if entered(n) {
                told.insert(collect);
                found.push(Diagnostic {
                    attribute: Some("componentType".to_string()),
                    ..Diagnostic::info(
                        "cells-collect-numbers-may-change",
                        Some(collect),
                        "A reader can change whether a math here is a number. This `<collect>` gathers it only while it is one.".into(),
                    )
                });
                break;
            }
            stack.extend(g.reads(n));
        }
    }
    found
}

/// What attribute `name.attr` of the element named `name` is written as
/// (`$p.hide` of `<p name="p" hide="$a or $b">`: `$a or $b`), for a warning
/// that quotes why the value can't change (DIAGNOSTICS-2.3, #3178). None
/// when `written` is not one name and an attribute, or no one element has
/// the name.
fn written_as(d: &crate::dast::Dast, written: &str) -> Option<String> {
    use crate::dast::{NodeId, NodeKind};
    let (name, attr) = written.split_once('.')?;
    if attr.contains(['.', '[']) || name.contains('[') {
        return None;
    }
    let named = |n: NodeId| {
        d.kind(n) == NodeKind::Element
            && d.attr_peek(n, "name").is_some_and(|a| {
                d.attr_children(a)
                    .iter()
                    .map(|&k| d.str(k))
                    .collect::<String>()
                    .trim()
                    == name
            })
    };
    let mut hits = NodeId::below(d.len()).filter(|&n| named(n));
    let el = hits.next()?;
    if hits.next().is_some() {
        return None;
    }
    let a = d.attr_peek(el, attr)?;
    let text: String = d
        .attr_children(a)
        .iter()
        .map(|&k| match d.kind(k) {
            NodeKind::Macro => format!("${}", d.macro_written(k)),
            _ => d.str(k).to_string(),
        })
        .collect();
    let text = text.trim().to_string();
    (!text.is_empty()).then_some(text)
}
