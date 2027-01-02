//! Define over the template graph (ADR 0032, step 8; ADR 0035), as a
//! build defines its slots (`build/define.rs`): aliased nodes
//! merged into the cells they will share, each cell's defining node, the
//! flags that hold each cell, the author's binary operators oriented (ADR
//! 0026), the prefill rule, and the two walks, writable (ADR 0018) and
//! live (ADR 0019), from which each port's attributes follow.
//!
//! A walk reads a cell through its definition ([`CellDef`]), which offers
//! what the cell needs (what its definition reads, and the flags that hold
//! it) and where a request on it goes (the inputs its inverse may write,
//! nowhere when a constant flag holds it).

use super::*;
use crate::compile::FxMap;
use crate::components::containers::spreadsheet::placement;
use crate::error::Error;

/// What define made of the graph: the cells, and each node's class.
pub(crate) struct Defined {
    /// Each node's cell, named by the node the union-find merged it under.
    cell_of: Vec<GraphNode>,
    /// Each cell's defining node, by the cell.
    def: Vec<GraphNode>,
    /// The flags that hold each cell.
    flags: FxMap<GraphNode, Vec<GraphNode>>,
    /// The cells a constant flag holds: no request passes them.
    held_always: Vec<bool>,
    /// Per node, whether it is a given value a student's action can write.
    pub(crate) essential: Vec<bool>,
    /// Per node, whether the document computes its cell.
    pub(crate) live: Vec<bool>,
    /// Each writable node's first input to reach it, by its position in
    /// the graph's components: what a refused load-time choice names
    /// (ADR 0037).
    pub(crate) written_by: FxMap<GraphNode, u32>,
    /// Per symbolic template, whether its inverse writes its leaves: a
    /// `<matrix>`'s (ADR 0060), a `<math>`'s (CORE-REQUESTS row 77).
    matrix_templates: Vec<bool>,
}

/// One cell as one of its definitions defines it, and what holds it.
struct CellDef<'a> {
    node: GraphNode,
    def: &'a Def,
    flags: &'a [GraphNode],
    held_always: bool,
    /// The inputs a symbolic template's inverse may write: every one of a
    /// `<matrix>`'s (ADR 0060), else none.
    template_writes: u64,
    /// For a stand-in for the pick of a select, that prop of every option:
    /// the build's pick is any one of them, so a request may land on each,
    /// whichever the operator reading them would write.
    options: &'a [GraphNode],
}

impl<'a> CellDef<'a> {
    /// What the cell needs: what its definition reads, and its flags.
    fn needs(&self) -> impl Iterator<Item = GraphNode> + 'a {
        self.def.reads().iter().chain(self.flags).copied()
    }

    /// Where a request on the cell goes: the inputs its inverse may write
    /// (every one of an alias's or a vector output's), and nowhere when a
    /// constant flag holds it.
    fn request_targets(&self) -> impl Iterator<Item = GraphNode> + 'a {
        let mask = match self.def {
            Def::Op(op) => match **op {
                GraphOp::Spec(spec) => spec.writes(),
                GraphOp::Template(_) => self.template_writes,
            },
            _ => u64::MAX,
        };
        let reads = if self.held_always {
            &[][..]
        } else {
            self.def.reads()
        };
        let options = if self.held_always {
            &[][..]
        } else {
            self.options
        };
        reads
            .iter()
            .enumerate()
            .filter(move |&(k, _)| crate::program::writes_input(mask, k))
            .map(|(_, &n)| n)
            .chain(options.iter().copied())
    }
}

/// What `Define::orient` knows of a cell.
#[derive(Clone, Copy, Default)]
struct Leads {
    /// A request on it reaches state.
    written: bool,
    /// It is a changeable value to a formula that reads it: a request on it
    /// reaches state, or would past the author's operators that have no
    /// inverse (`$a^2`, `$a + $b`), or it is computed from a value.
    changes: bool,
    /// It is a value ([`ComponentType::is_changeable_value`]) no constant
    /// flag holds, or computed from one (`sum($r)`), not a parameter (a
    /// sequence's `from`).
    value: bool,
    /// It is a value a constant flag holds (an entry of a fixed list), or
    /// one picked among such: a constant, whatever picks it.
    fixed: bool,
}

/// A port no stage gave a value, a bug in the core: an error at its
/// element, or at the nearest around it that is written, so that the rest
/// of the document loads.
fn never_defined(g: &TemplateGraph, c: CompiledRef<'_>, s: usize) -> Failure {
    let node = &g.nodes[s];
    let mut what = "a made component".to_string();
    let mut at = c.plans.templates[node.template.index()].parent;
    if let NodeKind::Port { elem, port } = node.kind {
        let ty = c.plans.templates[node.template.index()]
            .row(elem)
            .component_type;
        let prop = ty.prop_defs().get(port as usize).map_or("", |p| p.name);
        what = format!("<{}>'s `{prop}`", ty.tag());
        at = Some((node.template, elem));
    }
    let mut written = None;
    while let (Some((t, e)), None) = (at, written) {
        let tpl = &c.plans.templates[t.index()];
        written = Some(tpl.row(e).node).filter(|&n| n != NodeId::NONE);
        // What holds it, in its template or around it.
        let holds = |x: &ElemId| {
            let kids = &tpl.row(*x).children;
            kids.iter().any(|k| matches!(k, Child::Elem(k) if *k == e))
        };
        at = ElemId::below(tpl.elems.len())
            .find(holds)
            .map(|x| (t, x))
            .or(tpl.parent);
    }
    Failure {
        error: Error::Internal(format!("{what} was given no value")),
        node: written,
    }
}

/// The nearest element around element `at` whose type `is` one.
fn holder(
    c: CompiledRef<'_>,
    at: (TemplateId, ElemId),
    is: impl Fn(crate::components::ComponentType) -> bool,
) -> Option<(TemplateId, ElemId)> {
    let (mut t, mut e) = at;
    loop {
        let tpl = &c.plans.templates[t.index()];
        let holds = |x: &ElemId| {
            (tpl.row(*x).children.iter()).any(|k| matches!(k, Child::Elem(k) if *k == e))
        };
        (t, e) = match ElemId::below(tpl.elems.len()).find(holds) {
            Some(x) => (t, x),
            None => tpl.parent?,
        };
        if is(c.plans.templates[t.index()].row(e).component_type) {
            return Some((t, e));
        }
    }
}

/// Define `g`, the template graph of `c`: merge, orient (which turns
/// operators of `g` round), check the prefill rule, and walk. A prefill
/// the rule refuses names its element to box.
pub(crate) fn define(
    g: &mut TemplateGraph,
    c: CompiledRef<'_>,
) -> std::result::Result<Defined, Failure> {
    let n = g.nodes.len();
    let mut uf: Vec<u32> = (0..n as u32).collect();
    fn find(uf: &mut [u32], mut x: u32) -> u32 {
        while uf[x as usize] != x {
            let p = uf[x as usize];
            uf[x as usize] = uf[p as usize];
            x = p;
        }
        x
    }
    for (s, def) in g.defs.iter().enumerate() {
        if let Def::Alias(t) = def {
            let (ra, rb) = (find(&mut uf, s as u32), find(&mut uf, t.get()));
            if ra != rb {
                uf[ra as usize] = rb;
            }
        }
    }
    let cell_of: Vec<GraphNode> = (0..n as u32)
        .map(|s| GraphNode::new(find(&mut uf, s)))
        .collect();
    // The one node of each cell that is not an alias defines it.
    let mut def = vec![GraphNode::NONE; n];
    for (s, d) in g.defs.iter().enumerate() {
        match d {
            Def::Alias(_) => {}
            Def::Unset => return Err(never_defined(g, c, s)),
            _ => def[cell_of[s].index()] = GraphNode::from_index(s),
        }
    }
    // A cell of aliases with no definer is a recurrence folded onto
    // itself, which the cycle check has judged: a constant.
    for (s, root) in cell_of.iter().enumerate() {
        let root = root.index();
        if def[root].is_none() {
            g.defs[s] = Def::Const(Known::of(f64::NAN));
            def[root] = GraphNode::from_index(s);
        }
    }
    let mut flags: FxMap<GraphNode, Vec<GraphNode>> = FxMap::default();
    for &(s, f) in &g.holds {
        let held = flags.entry(cell_of[s.index()]).or_default();
        if !held.contains(&f) {
            held.push(f);
        }
    }
    let mut held_always = vec![false; n];
    #[allow(clippy::iter_over_hash_type, reason = "each sets its own cell's entry")]
    for (&cell, fs) in &flags {
        held_always[cell.index()] = fs.iter().any(|f| {
            // A math handle's value is the engine's, and not zero.
            matches!(g.defs[def[cell_of[f.index()].index()].index()],
                Def::Const(v) if v.get().is_none_or(|v| v != 0.0))
        });
    }
    let mut d = Defined {
        cell_of,
        def,
        flags,
        held_always,
        essential: Vec::new(),
        live: Vec::new(),
        written_by: FxMap::default(),
        matrix_templates: g.templates.iter().map(|op| op.writes_through()).collect(),
    };
    d.orient(g);
    d.prefill_rule(g, c)?;
    (d.essential, d.written_by) = d.writable(g, |_, _, _| true);
    // A copy's seeded value is a snapshot, state whether or not a
    // student can write it: a rebuild carries it, never seeding it
    // again (ADR 0056).
    #[allow(clippy::iter_over_hash_type, reason = "each sets its own flag")]
    for &n in &g.copied_seeds {
        d.essential[n.index()] = true;
    }
    d.live = d.live_nodes(g);
    Ok(d)
}

impl Defined {
    /// The cell node `n` will share.
    pub(super) fn cell_of(&self, n: GraphNode) -> GraphNode {
        self.cell_of[n.index()]
    }

    /// The node that defines `cell`.
    pub(super) fn def(&self, cell: GraphNode) -> GraphNode {
        self.def[cell.index()]
    }

    /// Whether node `n` defines its cell.
    pub(super) fn defines(&self, n: GraphNode) -> bool {
        self.def(self.cell_of(n)) == n
    }

    /// The flags that hold `cell`, in the order the holds listed them.
    pub(super) fn flags(&self, cell: GraphNode) -> &[GraphNode] {
        self.flags.get(&cell).map_or(&[], Vec::as_slice)
    }

    fn def_of<'a>(&'a self, g: &'a TemplateGraph, node: GraphNode, def: &'a Def) -> CellDef<'a> {
        let cell = self.cell_of(node);
        CellDef {
            node,
            def,
            flags: self.flags.get(&cell).map_or(&[], Vec::as_slice),
            held_always: self.held_always[cell.index()],
            template_writes: match def {
                Def::Op(op)
                    if matches!(**op, GraphOp::Template(k)
                        if self.matrix_templates.get(k as usize) == Some(&true)) =>
                {
                    u64::MAX
                }
                _ => 0,
            },
            options: g.select_reads.get(&node).map_or(&[], Vec::as_slice),
        }
    }

    /// Whether `cell` holds a counted value (ADR 0028).
    fn counted_cell(&self, g: &TemplateGraph, cell: GraphNode) -> bool {
        g.counted.iter().any(|&s| self.cell_of(s) == cell)
    }

    /// Walk backward over the cells: from the cells on `stack`, each cell
    /// `enter` admits is given to `edge` as its definition, then as each
    /// other definition its nodes have (later ones and `extra`), and
    /// `edge` pushes the cells to go on to.
    fn walk(
        &self,
        g: &TemplateGraph,
        mut stack: Vec<GraphNode>,
        extra: &[(GraphNode, Def)],
        mut enter: impl FnMut(GraphNode) -> bool,
        mut edge: impl FnMut(CellDef<'_>, &mut Vec<GraphNode>),
    ) {
        let mut seen = vec![false; g.nodes.len()];
        let mut besides: FxMap<GraphNode, Vec<&(GraphNode, Def)>> = FxMap::default();
        for entry in g.later.iter().chain(extra) {
            besides
                .entry(self.cell_of(entry.0))
                .or_default()
                .push(entry);
        }
        while let Some(cell) = stack.pop() {
            if std::mem::replace(&mut seen[cell.index()], true) || !enter(cell) {
                continue;
            }
            let def = self.def[cell.index()];
            edge(self.def_of(g, def, &g.defs[def.index()]), &mut stack);
            if let Some(entries) = besides.get(&cell) {
                for (node, d) in entries {
                    edge(self.def_of(g, *node, d), &mut stack);
                }
            }
        }
    }

    /// Per node, whether it is a given value a student's action can write:
    /// one a request reaches from an input that no constant flag holds;
    /// and each such node's first input to reach it. From the inputs `starts`
    /// takes, of a component with so many public props, by position.
    fn writable(
        &self,
        g: &TemplateGraph,
        starts: impl Fn(&crate::compile::graph::GraphComp, usize, usize) -> bool,
    ) -> (Vec<bool>, FxMap<GraphNode, u32>) {
        let mut writable = vec![false; g.nodes.len()];
        let mut stack = Vec::new();
        // The input each cell on the walk was first reached from.
        let mut from: FxMap<GraphNode, u32> = FxMap::default();
        for (ci, comp) in g.comps.iter().enumerate() {
            let np = comp.n_public as usize;
            for pi in 0..np {
                if comp.component_type.is_input_prop(np, pi) && starts(comp, np, pi) {
                    let cell = self.cell_of(comp.base.offset(pi));
                    from.entry(cell).or_insert(ci as u32);
                    stack.push(cell);
                }
            }
        }
        // The walk takes cells from the end of its stack.
        stack.reverse();
        let mut written_by = FxMap::default();
        self.walk(
            g,
            stack,
            &[],
            |_| true,
            |def, stack| {
                let origin = from[&self.cell_of(def.node)];
                if let Def::Given(_) = def.def
                    && !def.held_always
                {
                    writable[def.node.index()] = true;
                    written_by.entry(def.node).or_insert(origin);
                }
                for n in def.request_targets() {
                    let cell = self.cell_of(n);
                    from.entry(cell).or_insert(origin);
                    stack.push(cell);
                }
            },
        );
        (writable, written_by)
    }

    /// Per node, whether it is a given value something the reader sees can
    /// write: as [`Self::essential`], but not from what a drag would move
    /// of a component no graph draws, nor a copy's value because it is
    /// carried (DIAGNOSTICS-2.7, #5341).
    pub(super) fn reached(&self, g: &TemplateGraph, c: CompiledRef<'_>) -> Vec<bool> {
        let called = &c.plans.called;
        // A reader types in a place of a spreadsheet shown, which writes what
        // the cell placed there reads: one always fixed or disabled takes
        // nothing typed.
        let always = |comp: &crate::compile::graph::GraphComp, k: usize| {
            comp.component_type.hold_prop(k).is_some_and(|pi| {
                let cell = self.cell_of(comp.base.offset(pi));
                matches!(g.defs[self.def(cell).index()],
                    Def::Const(v) if v.get().is_none_or(|v| v != 0.0))
            })
        };
        let is_sheet = |ty| placement::Sheet::of(ty).is_some();
        let shown: Vec<_> = (g.comps.iter())
            .filter(|comp| comp.rendered && is_sheet(comp.component_type))
            .filter(|comp| {
                ![0, crate::components::DISABLED]
                    .map(|k| always(comp, k))
                    .contains(&true)
            })
            .map(|comp| comp.elem)
            .collect();
        self.writable(g, |comp, np, pi| {
            let ty = comp.component_type;
            (comp.rendered && (comp.in_graph || !ty.is_graphical()))
                || ty.is_action_prop(np, pi)
                || placement::is_place(ty)
                    && comp
                        .elem
                        .is_some_and(|at| shown.contains(&holder(c, at, is_sheet)))
                || called.contains(&crate::dast::NodeId::NONE)
                || !called.is_empty()
                    && comp.elem.is_some_and(|(t, e)| {
                        called.contains(&c.plans.templates[t.index()].row(e).node)
                    })
        })
        .0
    }

    /// What a reader can change, of what a load-time choice may read: as
    /// [`Self::essential`] and [`Self::written_by`], but of what a drag would
    /// move of a component no graph draws, its own props alone (`$P.x`), not
    /// the values it is made from, which nothing else changes (CHOICES-2.1,
    /// #5346). `constant` says of each node whether no action at all changes
    /// it. None where nothing differs.
    pub(super) fn changeable(
        &self,
        g: &TemplateGraph,
        c: CompiledRef<'_>,
        constant: &[bool],
    ) -> Option<(Vec<bool>, FxMap<GraphNode, u32>)> {
        let called = &c.plans.called;
        let still = |comp: &crate::compile::graph::GraphComp| {
            comp.component_type.is_graphical()
                && !comp.in_graph
                && !called.contains(&crate::dast::NodeId::NONE)
                && !comp.elem.is_some_and(|(t, e)| {
                    called.contains(&c.plans.templates[t.index()].row(e).node)
                })
        };
        if !g.comps.iter().any(still) {
            return None;
        }
        let (mut writable, written_by) = self.writable(g, |comp, np, pi| {
            !still(comp) || comp.component_type.is_action_prop(np, pi)
        });
        #[allow(clippy::iter_over_hash_type, reason = "each sets its own flag")]
        for &n in &g.copied_seeds {
            writable[n.index()] = true;
        }
        if writable == self.essential {
            return None;
        }
        for comp in g.comps.iter().filter(|comp| still(comp)) {
            let np = comp.n_public as usize;
            for pi in (0..np).filter(|&pi| comp.component_type.is_input_prop(np, pi)) {
                let n = comp.base.offset(pi);
                writable[n.index()] |= !constant[n.index()];
            }
        }
        Some((writable, written_by))
    }

    /// Per node, whether its cell is live: reached from a root (a prop
    /// that is an output or that the core reads itself) through what each
    /// cell needs, a seed's source included.
    fn live_nodes(&self, g: &TemplateGraph) -> Vec<bool> {
        let mut stack: Vec<GraphNode> = g.view_reads.iter().map(|&n| self.cell_of(n)).collect();
        // The display settings a stand-in chooses among its members', where
        // one writes them, which the view reads through a copy of it.
        for made in &g.made {
            if !matches!(made.kind, MadeKind::StandIn { .. }) || made.base.is_none() {
                continue;
            }
            for pi in crate::document::DISPLAY_SETTINGS
                .iter()
                .filter_map(|name| made.component_type.prop_index(name))
                .filter(|&pi| pi < made.n_public)
            {
                let cell = self.cell_of(made.base.offset(pi));
                if self.chooses_a_written(g, cell, 16) {
                    stack.push(cell);
                }
            }
        }
        for comp in &g.comps {
            let (ty, np) = (comp.component_type, comp.n_public as usize);
            // Snapping reads a sticky group's settings and every point of
            // its members.
            let sticky = ty.is_sticky_group() || (comp.in_sticky && ty.sticky_layout().is_some());
            // A drawn component's style number, which the view resolves its
            // colors from (`Document::style_number`, #4227): one a value
            // gives (`styleNumber="$sn"`) is computed only when live; a
            // constant one is read from what is written.
            // A component given no ports (a copy left unplaced) has none.
            let style = ty.style_prop().filter(|&pi| {
                if comp.base.is_none() || pi >= np {
                    return false;
                }
                let cell = self.cell_of(comp.base.offset(pi));
                comp.rendered && !matches!(g.defs[self.def(cell).index()], Def::Const(_))
            });
            // What the view reads only where it is given (`sent_if_given`).
            let given = |pi: usize| {
                (comp.rendered || comp.as_value)
                    && !comp.base.is_none()
                    && ty.sent_if_given(pi).is_some_and(|when| {
                        let cell = self.cell_of(comp.base.offset(pi));
                        when.is_output(match &g.defs[self.def(cell).index()] {
                            Def::Const(v) => Some(v.get().unwrap_or(f64::NAN)),
                            _ => None,
                        })
                    })
            };
            for pi in 0..np {
                if sticky
                    || ty.is_root_prop(np, pi)
                    || style == Some(pi)
                    || given(pi)
                    || (comp.rendered && ty.is_rendered_prop(np, pi))
                    || (comp.as_value && ty.is_value_prop(pi))
                {
                    stack.push(self.cell_of(comp.base.offset(pi)));
                }
            }
        }
        let seeds: Vec<(GraphNode, Def)> = g
            .seeds
            .iter()
            .map(|&(s, from)| (s, Def::Alias(from)))
            .collect();
        let mut live = vec![false; g.nodes.len()];
        self.walk(
            g,
            stack,
            &seeds,
            |cell| {
                live[cell.index()] = true;
                true
            },
            |def, stack| stack.extend(def.needs().map(|n| self.cell_of(n))),
        );
        (0..g.nodes.len())
            .map(|s| live[self.cell_of[s].index()])
            .collect()
    }

    /// Whether `cell` chooses among values one of which is given, as the
    /// build's `chooses_a_written` tells.
    fn chooses_a_written(&self, g: &TemplateGraph, cell: GraphNode, depth: u32) -> bool {
        let choose = |cell: GraphNode| match &g.defs[self.def(cell).index()] {
            Def::Op(op) if matches!(**op, GraphOp::Spec(OpSpec::Vec(VecOp::Choose { .. }))) => {
                Some(op)
            }
            _ => None,
        };
        choose(cell).is_some_and(|op| {
            op.inputs()[1..].iter().any(|&n| {
                let n = self.cell_of(n);
                match &g.defs[self.def(n).index()] {
                    Def::Const(v) => !v.get().is_some_and(f64::is_nan),
                    _ if depth > 0 && choose(n).is_some() => {
                        self.chooses_a_written(g, n, depth - 1)
                    }
                    _ => true,
                }
            })
        })
    }

    /// The prefill rule (ADR 0012): a prefill reference must name a cell
    /// whose definition is not an operator, unless it holds a counted
    /// value. The seeded element is boxed.
    fn prefill_rule(
        &self,
        g: &TemplateGraph,
        c: CompiledRef<'_>,
    ) -> std::result::Result<(), Failure> {
        for &(s, from) in &g.seeds {
            let cell = self.cell_of(from);
            let computed = matches!(
                g.defs[self.def[cell.index()].index()],
                Def::Op(..) | Def::VecOut(..)
            );
            if computed && !self.counted_cell(g, cell) && !g.copied_seeds.contains(&s) {
                let node = match g.nodes[s.index()].kind {
                    NodeKind::Port { elem, .. } => {
                        let t = g.nodes[s.index()].template;
                        Some(c.plans.templates[t.index()].row(elem).node).filter(|n| !n.is_none())
                    }
                    _ => None,
                };
                let label = refuse::slot_label(g, c, from);
                let message = format!(
                    "prefill=\"${label}\": a prefill reference must name a value that is not computed"
                );
                return Err(Failure {
                    error: Error::Unsupported(message),
                    node,
                });
            }
        }
        Ok(())
    }

    /// Orient every binary operator lowered from the author's math: one
    /// whose second input leads to state and whose first does not is
    /// turned round (`Sub` to `RSub`, `Div` to `RDiv`, the rest swap), so
    /// a request writes the input that leads somewhere. Operators are
    /// oriented from their inputs up; a loop counts as not leading where
    /// it closes.
    fn orient(&self, g: &mut TemplateGraph) {
        if g.author_ops.is_empty() {
            return;
        }
        let n = g.nodes.len();
        let mut author = vec![false; n];
        for &s in &g.author_ops {
            author[s.index()] = true;
        }
        let mut later: FxMap<GraphNode, Vec<usize>> = FxMap::default();
        for (i, &(s, _)) in g.later.iter().enumerate() {
            later.entry(self.cell_of(s)).or_default().push(i);
        }
        // A cell's definitions: its defining node's, then its later ones.
        let sources_of = |cell: GraphNode| {
            std::iter::once(At::Node(self.def[cell.index()])).chain(
                later
                    .get(&cell)
                    .into_iter()
                    .flatten()
                    .map(|&i| At::Later(i)),
            )
        };
        let mut values = vec![false; n];
        for comp in g.comps.iter().filter(|c| !c.base.is_none()) {
            let np = comp.n_public as usize;
            for pi in (0..np).filter(|&pi| comp.component_type.is_changeable_value(np, pi)) {
                values[comp.base.offset(pi).index()] = true;
            }
        }
        const NEW: u8 = 0;
        const OPEN: u8 = 1;
        const DONE: u8 = 2;
        let mut state = vec![NEW; n];
        let mut leads = vec![Leads::default(); n];
        let mut stack: Vec<(GraphNode, bool)> = Vec::new();
        for k in 0..g.author_ops.len() {
            let first = self.cell_of(g.author_ops[k]);
            if state[first.index()] != NEW {
                continue;
            }
            stack.push((first, false));
            while let Some((cell, expanded)) = stack.pop() {
                let i = cell.index();
                if expanded {
                    let mut any = Leads::default();
                    let mut first_of = true;
                    for at in sources_of(cell).collect::<Vec<_>>() {
                        let one = self.orient_source(g, at, &leads, &author, &values);
                        any.written |= one.written;
                        any.changes |= one.changes;
                        any.value |= one.value;
                        any.fixed = one.fixed && (first_of || any.fixed);
                        first_of = false;
                    }
                    leads[i] = any;
                    state[i] = DONE;
                    continue;
                }
                if state[i] != NEW {
                    continue;
                }
                state[i] = OPEN;
                stack.push((cell, true));
                for at in sources_of(cell) {
                    let (node, def) = at.get(g);
                    for s in self.def_of(g, node, def).needs() {
                        let below = self.cell_of(s);
                        if state[below.index()] == NEW {
                            stack.push((below, false));
                        }
                    }
                }
            }
        }
    }

    /// Turn the operator at `at` round if it should be, and say whether
    /// its definition leads to state; every cell below it is decided.
    fn orient_source(
        &self,
        g: &mut TemplateGraph,
        at: At,
        leads: &[Leads],
        author: &[bool],
        values: &[bool],
    ) -> Leads {
        let leads_from = |s: GraphNode| leads[self.cell_of(s).index()].written;
        let changes = |s: GraphNode| leads[self.cell_of(s).index()].changes;
        let turn = match at.get(g) {
            (node, Def::Op(op))
                if matches!(**op, GraphOp::Spec(_))
                    && op.inputs().len() == 2
                    && author[node.index()]
                    && !leads_from(op.inputs()[0])
                    && leads_from(op.inputs()[1]) =>
            {
                let GraphOp::Spec(spec) = **op else {
                    unreachable!("matched above")
                };
                spec.swapped()
                    .map(|turned| (turned, op.inputs()[0], op.inputs()[1]))
            }
            _ => None,
        };
        if let Some((turned, a, b)) = turn {
            *at.get_mut(g) = Def::op(GraphOp::Spec(turned), vec![b, a]);
        }
        // A sum, a difference, a product or a quotient both of whose inputs
        // lead to state doesn't run backward (INTERACTION-2.2, #4120, #3608): no input is the one a
        // request writes, so none is; a drag or an action through it is
        // dropped, as the refuse analysis tells at load.
        let both = match at.get(g) {
            (node, Def::Op(op))
                if author[node.index()]
                    && op.inputs().len() == 2
                    && op.inputs().iter().all(|&s| changes(s))
                    && op.inputs().iter().any(|&s| leads_from(s)) =>
            {
                match **op {
                    GraphOp::Spec(OpSpec::Add) => {
                        Some((OpSpec::AddBoth, op.inputs()[0], op.inputs()[1]))
                    }
                    GraphOp::Spec(OpSpec::Sub) => {
                        Some((OpSpec::SubBoth, op.inputs()[0], op.inputs()[1]))
                    }
                    // `b - a`: the difference of the same two, the other way.
                    GraphOp::Spec(OpSpec::RSub) => {
                        Some((OpSpec::SubBoth, op.inputs()[1], op.inputs()[0]))
                    }
                    // Two changeable booleans compared, or joined
                    // (`$a and $b`, #3208).
                    GraphOp::Spec(OpSpec::SameTruth) => {
                        Some((OpSpec::Eq, op.inputs()[0], op.inputs()[1]))
                    }
                    GraphOp::Spec(OpSpec::And) => {
                        Some((OpSpec::AndBoth, op.inputs()[0], op.inputs()[1]))
                    }
                    GraphOp::Spec(OpSpec::Or) => {
                        Some((OpSpec::OrBoth, op.inputs()[0], op.inputs()[1]))
                    }
                    GraphOp::Spec(OpSpec::Mul) => {
                        Some((OpSpec::MulBoth, op.inputs()[0], op.inputs()[1]))
                    }
                    GraphOp::Spec(OpSpec::Div) => {
                        Some((OpSpec::DivBoth, op.inputs()[0], op.inputs()[1]))
                    }
                    // `b / a`: the quotient of the same two, the other way.
                    GraphOp::Spec(OpSpec::RDiv) => {
                        Some((OpSpec::DivBoth, op.inputs()[1], op.inputs()[0]))
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some((spec, a, b)) = both {
            *at.get_mut(g) = Def::op(GraphOp::Spec(spec), vec![a, b]);
        }
        let (node, def) = at.get(g);
        let def = self.def_of(g, node, def);
        let written = match def.def {
            Def::Given(_) => !def.held_always,
            _ => def.request_targets().any(leads_from),
        };
        // Computed, it changes with every value it reads, whatever its
        // inverse writes: in `$a^2 + $c`, or `$s + $c` with `$s` a sum
        // over a repeat (#5926), `$c` isn't the one changeable value. What
        // picks among fixed values isn't one: `$l[$k]` with the entries
        // fixed is a constant, whatever `$k` is.
        let reads_one = |of: &dyn Fn(GraphNode) -> bool| {
            !def.held_always && def.def.reads().iter().any(|&s| of(s))
        };
        let is_fixed = |s: GraphNode| leads[self.cell_of(s).index()].fixed;
        let fixed = match def.def {
            Def::Alias(s) => is_fixed(*s),
            Def::Op(op) if matches!(**op, GraphOp::Spec(OpSpec::Vec(v)) if v.picks()) => {
                def.request_targets().all(is_fixed)
            }
            _ => def.held_always && values[node.index()],
        };
        let value = match def.def {
            Def::Given(_) => written && values[node.index()],
            _ => !fixed && reads_one(&|s| leads[self.cell_of(s).index()].value),
        };
        let changes = written
            || value
            || match def.def {
                Def::Op(_) if author[node.index()] => reads_one(&changes),
                _ => def.request_targets().any(changes),
            };
        Leads {
            written,
            changes,
            value,
            fixed,
        }
    }

    /// Each port's attributes, per template by template slot: writable,
    /// live, a counted value, a document constant (a constant, or a given
    /// value no student's action can write, where its plan gives one), and
    /// a constant by `constant` (`eval::Constants`, ADR 0037).
    pub(crate) fn attrs(
        &self,
        g: &TemplateGraph,
        c: CompiledRef<'_>,
        constant: &[bool],
    ) -> Vec<Vec<PortAttrs>> {
        let constant = constant.to_vec();
        let n = g.nodes.len();
        let mut counted = vec![false; n];
        for &s in &g.counted {
            counted[s.index()] = true;
        }
        let mut document = vec![false; n];
        for &s in &g.document {
            document[s.index()] = match g.defs[s.index()] {
                Def::Const(_) => true,
                Def::Given(_) => !self.essential[s.index()],
                _ => false,
            };
        }
        let mut attrs: Vec<Vec<PortAttrs>> = c
            .plans
            .templates
            .iter()
            .map(|t| vec![PortAttrs::default(); t.sealed.n_slots as usize])
            .collect();
        for (s, node) in g.nodes.iter().enumerate() {
            let NodeKind::Port { elem, port } = node.kind else {
                continue;
            };
            let tpl = &c.plans.templates[node.template.index()];
            let reserved = tpl
                .plan(elem)
                .props
                .len()
                .max(tpl.row(elem).component_type.prop_defs().len());
            if port as usize >= reserved {
                continue;
            }
            let slot = tpl.sealed.elems[elem.index()]
                .slot_off
                .offset(port as usize);
            let a = &mut attrs[node.template.index()][slot.index()];
            for (marked, attr) in [
                (&self.essential, PortAttrs::WRITABLE),
                (&self.live, PortAttrs::LIVE),
                (&counted, PortAttrs::COUNTED),
                (&document, PortAttrs::DOCUMENT_CONSTANT),
                (&constant, PortAttrs::CONSTANT),
            ] {
                if marked[s] {
                    *a |= attr;
                }
            }
        }
        attrs
    }
}

/// Where one of a cell's definitions is: a node's own, or a later one.
#[derive(Clone, Copy)]
enum At {
    Node(GraphNode),
    Later(usize),
}

impl At {
    /// The node it defines, and the definition.
    fn get(self, g: &TemplateGraph) -> (GraphNode, &Def) {
        match self {
            At::Node(n) => (n, &g.defs[n.index()]),
            At::Later(i) => (g.later[i].0, &g.later[i].1),
        }
    }

    fn get_mut(self, g: &mut TemplateGraph) -> &mut Def {
        match self {
            At::Node(n) => &mut g.defs[n.index()],
            At::Later(i) => &mut g.later[i].1,
        }
    }
}
