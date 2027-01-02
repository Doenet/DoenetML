//! The template graph (ADR 0032, step 8): every live template stamped once
//! in the abstract, from the closed IR alone, where the abstract build,
//! which it replaced, stamped the document through a view that folded
//! every iteration into one. A node per port of every live element and of every component the
//! stamping makes beside them (an interface's stand-in, a whole pick's, a
//! case, a `$ref` child, a collect's copy, a point list's point), and per
//! value a read goes through (a leaf inside math, a choose over a dynamic
//! index, a gate); an edge per read, with the label of the reference that
//! made it, one coordinate per level of nesting of its target. An edge
//! with no label of its own keeps the levels its two ends share and resets
//! the rest.
//!
//! One iteration of each repeat stands for every iteration, every option
//! of a select and every case of a conditional content is stamped, and an
//! index lands in the one iteration it reads (`abstract_index`). The
//! stamping runs in the order a build resolves (`Builder::resolve_all`),
//! since what a later step sees depends on what an earlier one made: copies of a list type, `$ref` children with no
//! index, collects, point lists, indexed `$ref` children, the choices'
//! stand-ins, every port's reads, the aggregates, and last the holds.
//!
//! The compile's check runs over it: the stamping's own failures, an
//! element that cannot be built ([`Stamp::fail`]), the cycle and count
//! checks (`cycles.rs`), define and its walks (`define.rs`), and the
//! refuse warnings (`refuse.rs`). `build/coverage.rs` tests that it covers
//! every dependency of every build at every count (`tests/load_check_is_sound.rs`).
//!
//! Where it names a component or numbers one, it keeps the abstract
//! build's order, so its messages are the ones that build gave: every
//! component in the order that build made them.

use super::*;
use crate::compile::FxMap;
use crate::compile::ir::num_to_select_port;
use crate::components::SameCell;
use crate::components::{Collection, PropAt, PropSel};
use crate::error::Error;
use crate::fx::HashSet as FxSet;
use crate::program::{OpSpec, SymKind, VecOp};

mod aggregate;
mod cycles;
mod define;
mod eval;
mod expand;
mod math;
mod refuse;
mod rows;
mod signature;
mod walk;

pub(crate) use cycles::{CycleFindings, check_component_orders, check_cycles};
pub(crate) use define::define;
pub(crate) use eval::{Constants, check_choices, check_sizes};
pub(in crate::compile) use refuse::numbers_a_reader_makes;
pub(in crate::compile) use refuse::refuse_warnings;
pub(crate) use refuse::written_maths;
pub(crate) use signature::sign;

crate::index::index_type! {
    /// A node of the template graph: a position in its `nodes`.
    pub(crate) struct GraphNode;
}

/// How a reference moves one coordinate of the iteration position: the
/// referencing element's own position in that coordinate plus a shift, or
/// a position chosen independently of it (a literal index, a branch).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Coord {
    Keep(i64),
    Reset,
}

/// A reference's label: one [`Coord`] per level of nesting of its target,
/// what the read from its reader carries. The identity when every
/// coordinate is `Keep(0)`; in a build whose view does not fold
/// iterations, empty.
pub(crate) type Label = Vec<Coord>;

/// The coordinate an index step contributes: a shift of the referencing
/// element's position at the entered level when the index is that level's
/// own iteration index plus a literal, else a reset (a cell may name any
/// item).
pub(crate) fn index_coord(ip: &IndexPlan, src_depth: u32, entered: u32) -> Coord {
    let mut shift = 0i64;
    let mut iters = 0;
    let mut same_level = true;
    for t in &ip.terms {
        match t {
            IndexTerm::Const(c) => shift += c,
            IndexTerm::Iter(h) => {
                iters += 1;
                if src_depth.checked_sub(*h) != Some(entered) {
                    same_level = false;
                }
            }
            // Another iteration than the reader's own: nearly any.
            IndexTerm::Holding(_) | IndexTerm::Cell(..) => same_level = false,
        }
    }
    if iters == 1 && same_level {
        Coord::Keep(shift)
    } else {
        Coord::Reset
    }
}

/// What a read through an index needs for its referent to exist in every
/// build the session can reach (ADR 0037): a stable reference needs
/// nothing; one that lands past every count is the missing referent in
/// every build; one through a cell index is never proved stable; and the
/// rest need each index inside the count it indexes.
#[derive(Debug, Clone)]
pub(crate) enum Need {
    /// Never proved present: an index that is a cell.
    Unstable,
    /// Present when every condition holds.
    All(Vec<Cond>),
}

/// One index of a walk, which must land inside what it indexes.
#[derive(Debug, Clone)]
pub(crate) struct Cond {
    /// How many entries it indexes.
    pub(crate) count: Count,
    /// The index, read from template `from`.
    pub(crate) terms: Vec<IndexTerm>,
    pub(crate) from: TemplateId,
}

/// How many entries an index step indexes.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Count {
    /// A repeat's count, or a collect's: a node.
    Node(GraphNode),
    /// A fixed number: a point list's, or what a collect gathers when its
    /// count follows no repeat.
    Fixed(u32),
    /// A select's picks: its `numToSelect`.
    Picks(ChoiceId),
}

/// A value a scope decides (ADR 0028), which the graph holds no value of
/// for the evaluator: what it ranges over is its own (`eval.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScopeLeaf {
    /// The position of the iteration of the repeat whose body is the
    /// template.
    IterIndex(TemplateId),
    /// A `<selectFromSequence>`'s draw, in `[0, 1)`.
    Draw,
    /// A value its scope decides that the graph holds for one iteration or
    /// for every option at once: a section's number inside a repeat, or
    /// after a select. What it ranges over is not known (⊤).
    Varies,
}

/// What a node of the template graph is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NodeKind {
    /// Port `port` of element `elem` of the node's template.
    Port { elem: ElemId, port: u32 },
    /// Port `port` of a made component ([`TemplateGraph::made`]).
    Made { made: u32, port: u32 },
    /// A value a read goes through: a leaf inside math, a choose, a gate.
    Read,
}

/// A node: what it is, and the template it is stamped in, whose depth is
/// its depth.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Node {
    pub(crate) template: TemplateId,
    pub(crate) kind: NodeKind,
}

/// An operator as a build plans one: one the program runs, or
/// a symbolic template over its leaves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum GraphOp {
    Spec(OpSpec),
    /// A symbolic template ([`TemplateGraph::templates`]).
    Template(u32),
}

/// A symbolic template as a build plans one: math text `expr`
/// with `post` applied, its leaves its operator's inputs, in the text's
/// order, each a math leaf or a numeric one.
#[derive(Debug, Clone)]
pub(crate) struct TemplateOp {
    pub(crate) expr: ExprId,
    pub(crate) post: Post,
    pub(crate) math: Vec<bool>,
    /// Per reference leaf of the text, in order: `None` when it binds one
    /// leaf, else its shape and how many leaves it binds (ADR 0089).
    pub(crate) shaped: Vec<Option<(crate::compile::ir::expr::LeafShape, u32)>>,
    /// A lowered math's expression, made only while its value, the
    /// operator's first input before the leaves, is missing (ADR 0046).
    pub(crate) blank: bool,
    /// The text is one reference alone, no [`SymText::Piece`]: it writes
    /// nothing through.
    pub(crate) lone: bool,
}

impl TemplateOp {
    /// Whether a request on its value writes its leaves.
    pub(crate) fn writes_through(&self) -> bool {
        self.post.writes_through(self.blank, self.lone)
    }

    /// The template as a tree, its k-th leaf the cell `leaf(k)`, as the
    /// operator's inputs after a `blank` one's value are: a reference leaf
    /// binds one, or a tuple or a list of several (ADR 0089). None where the
    /// text does not parse.
    pub(super) fn tree(
        &self,
        c: CompiledRef<'_>,
        engine: &mut crate::sym::Engine,
        leaf: &mut dyn FnMut(u32) -> u32,
    ) -> Option<Tree<u32>> {
        let tree = c.plans.sym_text[&self.expr]
            .parse_tree::<RefId>(c.dast, engine)
            .ok()?;
        let mut k = 0;
        let mut occurrence = 0;
        let tree = tree.try_expand_leaves(
            &mut |_, _| {
                let mut next = || {
                    let cell = Tree::Cell {
                        cell: leaf(k),
                        math: self.math[k as usize],
                    };
                    k += 1;
                    cell
                };
                let tree = match self.shaped.get(occurrence).copied().flatten() {
                    None => next(),
                    Some((shape, n)) => {
                        let cells = (0..n).map(|_| next()).collect();
                        shape
                            .tree(cells)
                            .unwrap_or_else(|| Tree::Sym("missing".into()))
                    }
                };
                occurrence += 1;
                Ok::<_, std::convert::Infallible>(tree)
            },
            &|_| false,
        );
        Some(tree.unwrap_or_else(|never| match never {}))
    }
}

/// Where a math value a node holds comes from, which the compile has no
/// engine to make: a given tree, or a constant math text with its post.
#[derive(Debug, Clone)]
pub(crate) enum MathOrigin {
    Tree(Tree<RefId>),
    Constant(ExprId, Post),
}

/// The handle `engine` makes of a math value from `origin`, as a build
/// makes it: what the signature prints and the evaluator evaluates, each
/// with an engine of its own.
pub(super) fn math_handle(
    engine: &mut crate::sym::Engine,
    c: CompiledRef<'_>,
    origin: &MathOrigin,
) -> crate::sym::Handle {
    match origin {
        MathOrigin::Tree(tree) => engine.import(tree),
        MathOrigin::Constant(expr, post) => {
            let sym = &c.plans.sym_text[expr];
            let h = match sym.parse_tree::<RefId>(c.dast, engine) {
                Ok(tree) => engine.import(&tree),
                Err(_) => sym
                    .parse_constant(c.dast, engine)
                    .expect("a constant math text parses"),
            };
            post.apply(engine, h)
        }
    }
}

/// What defines a node, as a build's source defines its slot.
/// A value is kept where the compile knows it: a math handle's is the
/// engine's, which the compile has none of.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Def {
    /// Not defined yet: only while stamping.
    Unset,
    /// A given value: essential when a student's action can write it, a
    /// constant otherwise.
    Given(Known),
    /// A constant.
    Const(Known),
    Alias(GraphNode),
    /// An operator over its inputs, in order; for a vector operator, its
    /// first output.
    Op(OpBox),
    /// Output `k` of the vector operator at the node.
    VecOut(GraphNode, u8),
}

/// An operator and its inputs, in one box: every node of the template
/// graph has a [`Def`], so its largest variant sets the size of all of
/// them (#3021), and a pointer keeps it at 24 bytes, not 32. It reads as
/// the operator; [`OpBox::inputs`] are its inputs.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct OpBox(Box<(GraphOp, Box<[GraphNode]>)>);

impl OpBox {
    /// The operator's inputs, in order.
    pub(crate) fn inputs(&self) -> &[GraphNode] {
        &self.0.1
    }
}

impl std::ops::Deref for OpBox {
    type Target = GraphOp;
    fn deref(&self) -> &GraphOp {
        &self.0.0
    }
}

// Every node of the template graph has one (#3021): an `Option<f64>`
// would make it 24, so a value the compile may not know is [`Known`].
const _: () = assert!(std::mem::size_of::<Def>() <= 16);

/// A number the compile knows, or none (a math the engine holds), in the
/// eight bytes of an `f64`: none is a NaN whose bits no computation makes,
/// so every node's [`Def`] is 16 bytes, not the 24 an `Option<f64>` makes
/// it (#3021).
#[derive(Clone, Copy)]
pub(crate) struct Known(u64);

impl Known {
    /// A signalling NaN's bits, which no arithmetic gives (it quiets).
    const UNKNOWN: u64 = 0x7ff4_c0de_0000_0001;
    /// None: a value the compile does not know.
    pub(crate) const NONE: Known = Known(Self::UNKNOWN);

    /// The number `v`.
    pub(crate) fn of(v: f64) -> Known {
        debug_assert_ne!(
            v.to_bits(),
            Self::UNKNOWN,
            "a number is never the unknown's bits"
        );
        Known(v.to_bits())
    }

    /// The number, or None.
    pub(crate) fn get(self) -> Option<f64> {
        (self.0 != Self::UNKNOWN).then(|| f64::from_bits(self.0))
    }
}

impl From<Option<f64>> for Known {
    fn from(v: Option<f64>) -> Known {
        v.map_or(Known::NONE, Known::of)
    }
}

impl PartialEq for Known {
    fn eq(&self, other: &Known) -> bool {
        self.get() == other.get()
    }
}

impl std::fmt::Debug for Known {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.get().fmt(f)
    }
}

impl Def {
    /// Operator `op` over `inputs`, boxed together ([`OpBox`]).
    pub(crate) fn op(op: GraphOp, inputs: Vec<GraphNode>) -> Def {
        Def::Op(OpBox(Box::new((op, inputs.into_boxed_slice()))))
    }

    /// What the definition reads: an alias its target, an operator its
    /// inputs, a vector output its head.
    pub(crate) fn reads(&self) -> &[GraphNode] {
        match self {
            Def::Alias(t) | Def::VecOut(t, _) => std::slice::from_ref(t),
            Def::Op(o) => o.inputs(),
            Def::Unset | Def::Given(_) | Def::Const(_) => &[],
        }
    }
}

/// What a made component is, which says what its ports hold.
#[derive(Debug, Clone)]
pub(crate) enum MadeKind {
    /// What reads an interface name of a choice in every branch, or a
    /// whole pick of a select in every option: each port holds what any
    /// member holds at its position.
    StandIn { members: Vec<Comp> },
    /// A `$ref` child, a collect's copy of what it gathered, or a point
    /// list's point: each port holds what it aliases, if anything.
    Alias,
    /// One case of a conditional content: `active` while it is chosen.
    Case,
}

/// A component the stamping makes that no template element is.
#[derive(Debug, Clone)]
pub(crate) struct Made {
    pub(crate) component_type: ComponentType,
    pub(crate) template: TemplateId,
    pub(crate) base: GraphNode,
    pub(crate) n_public: usize,
    pub(crate) kind: MadeKind,
    /// Its children: a case's branch.
    pub(crate) children: Vec<Comp>,
    /// The component it belongs to without being its child: a stand-in's
    /// choice.
    pub(crate) owner: Option<Comp>,
    /// The element whose `$ref` child it is, in its template; none for one
    /// that stands in the template itself.
    pub(crate) placed_in: Option<ElemId>,
    /// The collect it copies, whose gathered items are its children, as
    /// the build gives a copy of a collect copies of them (CORE-REQUESTS
    /// row 97).
    pub(crate) gathers_of: Option<Comp>,
}

/// A component as the stamping knows it: an element of a template, or a
/// made one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Comp {
    Elem(TemplateId, ElemId),
    Made(u32),
}

/// The template graph.
#[derive(Debug, Default)]
pub(crate) struct TemplateGraph {
    pub(crate) nodes: Vec<Node>,
    /// What defines each node.
    pub(crate) defs: Vec<Def>,
    /// What else defines a node in iterations after the first (a
    /// specialization's other source), which its reads include.
    pub(crate) later: Vec<(GraphNode, Def)>,
    /// What each node reads, its definition's reads and its later ones',
    /// one after another: node `n`'s from `read_start[n]` to
    /// `read_start[n + 1]`.
    read_start: Vec<u32>,
    read_list: Vec<GraphNode>,
    /// Each held node with a flag that holds it, once per flag.
    pub(crate) holds: Vec<(GraphNode, GraphNode)>,
    /// Each given math node seeded from another's value when first built
    /// (a prefill), with that node.
    pub(crate) seeds: Vec<(GraphNode, GraphNode)>,
    /// The seeded nodes that are a copy with state's (ADR 0056): each takes
    /// its source's value as it is, of its own type.
    pub(crate) copied_seeds: HashSet<GraphNode>,
    /// The hide cells of each ordered list that a row or an entry's
    /// reference elsewhere hides by, which the view reads wherever the
    /// list is ([`Stamp::view_reads_hides`]).
    pub(crate) view_reads: Vec<GraphNode>,
    /// Each literal index a reference asks a pick of a select by, which
    /// the check holds to the most the select picks (DIAGNOSTICS-2.7).
    pub(crate) pick_indexes: Vec<(ChoiceId, i64, RefId)>,
    /// Each literal index a reference asks an entry of a list of a live
    /// length by, with the list and the node of its length: held so too
    /// where a selection draws the list.
    pub(crate) list_indexes: Vec<(Comp, GraphNode, i64, RefId)>,
    /// Each reference whose literal index is past the entries a math is
    /// written with, and the math's node: an error where that can't change,
    /// else an info (DIAGNOSTICS-2.7, #5341).
    pub(crate) past_written: Vec<(GraphNode, RefId)>,
    /// Each of the plans' `written_ends`, by its index's node, with how many
    /// entries there are and the nodes of a math named whole, which are to
    /// be what nothing changes.
    pub(crate) written_ends: Vec<(GraphNode, usize, Vec<GraphNode>, RefId)>,
    /// What each of the plans' `credit_refs` reads, with the reference's
    /// node.
    pub(crate) credits: Vec<(GraphNode, crate::dast::NodeId)>,
    /// Each index a value gives (`$l[$k]`) into the entries a list, a
    /// repeat or a collect has, with how many it has and the node of its length where that can
    /// change: past the end, where the load fixes the index, a warning
    /// (DIAGNOSTICS-2.2, #5214).
    pub(crate) value_indexes: Vec<(GraphNode, usize, Option<GraphNode>, RefId)>,
    /// The operators lowered from the author's math, in the order lowered,
    /// which define orients.
    pub(crate) author_ops: Vec<GraphNode>,
    /// The counted values' nodes (ADR 0028); a node may be listed more
    /// than once.
    pub(crate) counted: Vec<GraphNode>,
    /// Each section's or equation's number with the counts of the
    /// repeats and load-time choices before it in its sequence, which
    /// decide it: a count that reads it is a loop (#4346).
    pub(crate) number_counts: Vec<(GraphNode, Vec<GraphNode>)>,
    /// Each case a collect gathers through, by the node that says whether
    /// it is shown, with the nodes of what the collect makes: one that reads
    /// them is a loop (#3848).
    pub(crate) gates: Vec<(GraphNode, Vec<GraphNode>)>,
    /// Each collect whose count only its repeats' decide, by its count's
    /// node: the collect, and the template of each thing it gathers.
    pub(crate) gathered: Vec<(GraphNode, (TemplateId, ElemId), Vec<TemplateId>)>,
    /// The spreadsheet cells a later cell at their place displaces, where
    /// every build places them alike: nothing in their spreadsheet is
    /// looked through.
    pub(crate) displaced_cells: Vec<NodeId>,
    /// Each math a collect of numbers gathers while its value is one
    /// (VALUES-1.8): the collect's tag, and the node of that value.
    pub(crate) maybe_numbers: Vec<(NodeId, GraphNode)>,
    /// The nodes whose plan gives a document constant if they are one.
    pub(crate) document: Vec<GraphNode>,
    /// The symbolic templates, by [`GraphOp::Template`].
    pub(crate) templates: Vec<TemplateOp>,
    /// The nodes whose cell is not a number, with what it holds, as a
    /// build types its slots (`Expanded::typed_slots`).
    pub(crate) typed: Vec<(GraphNode, crate::program::ValueType)>,
    /// Where each math value a definition holds comes from, by node.
    pub(crate) math: FxMap<GraphNode, MathOrigin>,
    /// The labels of reads that are not the identity, by (reader, read).
    pub(crate) labels: FxMap<(GraphNode, GraphNode), Label>,
    /// Each element's first port, per template; NONE for an element with
    /// no ports yet.
    pub(crate) ports: Vec<Vec<GraphNode>>,
    /// How many ports each element has, per template.
    pub(crate) n_ports: Vec<Vec<u32>>,
    pub(crate) made: Vec<Made>,
    /// Each template's parent template; None for the document's.
    pub(crate) parent: Vec<Option<TemplateId>>,
    /// Each template's depth: how many iterations and branches enclose it.
    pub(crate) depth: Vec<u32>,
    /// Whether each template is stamped.
    pub(crate) stamped: Vec<bool>,
    /// Every live repeat, each after the repeats its iterations stamp.
    pub(crate) repeats: Vec<(TemplateId, ElemId)>,
    /// Each copy of a list type that took its referent's ports, with how
    /// many are public.
    pub(crate) list_copies: FxMap<(TemplateId, ElemId), usize>,
    /// The kind of the entries of each copy, of either kind, of an
    /// element that decides its entries (ADR 0053): its referent's.
    pub(crate) own_entries: FxMap<Comp, EntryKind>,
    /// Every component the stamping makes, in the order it makes them
    /// (the abstract build's, so a message shows a component as that
    /// build did): what define's walks and the refuse warnings read of
    /// it.
    pub(crate) comps: Vec<GraphComp>,
    /// What each walk through an index needs to be stable (ADR 0037).
    pub(crate) needs: Vec<Need>,
    /// The need of each read a walk through an index made, by (reader,
    /// read): a hold's flag's read among them.
    pub(crate) read_needs: FxMap<(GraphNode, GraphNode), u32>,
    /// The scope leaves whose value the graph does not hold, by node.
    pub(crate) scope_leaves: FxMap<GraphNode, ScopeLeaf>,
    /// Each port of a select's stand-in, which holds what the member a
    /// build picks holds: its members' nodes at its position, the
    /// missing value past a member's end. The graph reads them without
    /// their values mattering; the evaluator reads them as any of them.
    pub(crate) select_reads: FxMap<GraphNode, Vec<GraphNode>>,
}

/// A component as define's walks read it: its type, its public ports, and
/// where it is placed.
#[derive(Debug, Clone, Copy)]
pub(crate) struct GraphComp {
    pub(crate) component_type: ComponentType,
    /// Its first port; its public ports follow.
    pub(crate) base: GraphNode,
    pub(crate) n_public: u32,
    /// All its ports, the hidden ones after the public.
    pub(crate) n_ports: u32,
    /// Whether a renderer shows it.
    pub(crate) rendered: bool,
    /// Whether a graph draws it, where it may be dragged.
    pub(crate) in_graph: bool,
    /// Whether it is drawn in text as its value, not rendered there (a
    /// function outside a graph): its default prop an output.
    pub(crate) as_value: bool,
    /// Whether it is under a sticky group, where snapping reads it.
    pub(crate) in_sticky: bool,
    /// Its parent's position in `comps`, when the stamping was asked for
    /// parents (`template_graph_with_parents`); `u32::MAX` for none.
    pub(crate) parent: u32,
    /// The element it is, if it is one.
    pub(crate) elem: Option<(TemplateId, ElemId)>,
    /// The kind of its entries, when it decides them (ADR 0053).
    pub(crate) own_entry: Option<EntryKind>,
}

impl GraphComp {
    /// The layout of its list (ADR 0053).
    pub(crate) fn shape(&self) -> ListShape {
        ListShape::new(self.component_type, self.own_entry)
    }

    /// The name of its public port `pi`.
    pub(crate) fn prop_name(&self, pi: usize) -> Option<std::borrow::Cow<'static, str>> {
        self.shape().prop_name(self.n_public as usize, pi)
    }
}

impl TemplateGraph {
    /// What node `n` reads: its definition's reads and its later ones'.
    pub(crate) fn reads(&self, n: GraphNode) -> &[GraphNode] {
        let (a, b) = (self.read_start[n.index()], self.read_start[n.index() + 1]);
        &self.read_list[a as usize..b as usize]
    }

    /// The node of port `port` of element `e` of template `t`.
    pub(crate) fn port(&self, t: TemplateId, e: ElemId, port: usize) -> GraphNode {
        debug_assert!(port < self.n_ports[t.index()][e.index()] as usize);
        self.ports[t.index()][e.index()].offset(port)
    }

    /// The label of the read `u -> v`: its own, else the levels the two
    /// ends' templates share kept and the rest of `v`'s reset.
    pub(crate) fn label(&self, u: GraphNode, v: GraphNode) -> Label {
        if let Some(l) = self.labels.get(&(u, v)) {
            return l.clone();
        }
        let (mut a, mut b) = (
            self.nodes[u.index()].template,
            self.nodes[v.index()].template,
        );
        let dv = self.depth[b.index()];
        while self.depth[a.index()] > self.depth[b.index()] {
            a = self.parent[a.index()].expect("a deeper template has a parent");
        }
        while self.depth[b.index()] > self.depth[a.index()] {
            b = self.parent[b.index()].expect("a deeper template has a parent");
        }
        while a != b {
            a = self.parent[a.index()].expect("templates share the document");
            b = self.parent[b.index()].expect("templates share the document");
        }
        let shared = self.depth[a.index()] as usize;
        let mut label = vec![Coord::Keep(0); shared];
        label.resize(dv as usize, Coord::Reset);
        label
    }
}

/// The template graph of `c`, whatever an element that cannot be built
/// reads as: what the tests compare builds with.
#[cfg(feature = "testing")]
pub(crate) fn template_graph(c: CompiledRef<'_>) -> TemplateGraph {
    stamp_graph(c, false).0
}

/// The template graph of `c`, or the first failure stamping it met, an
/// element that cannot be built, which names the element to box.
pub(crate) fn template_graph_checked(
    c: CompiledRef<'_>,
) -> std::result::Result<TemplateGraph, Failure> {
    match stamp_graph(c, false) {
        (g, None) => Ok(g),
        (_, Some(f)) => Err(f),
    }
}

/// `template_graph_checked`, each component with its parent: what the
/// input signature reads.
pub(crate) fn template_graph_with_parents(
    c: CompiledRef<'_>,
) -> std::result::Result<TemplateGraph, Failure> {
    match stamp_graph(c, true) {
        (g, None) => Ok(g),
        (_, Some(f)) => Err(f),
    }
}

fn stamp_graph(c: CompiledRef<'_>, parents: bool) -> (TemplateGraph, Option<Failure>) {
    let n = c.plans.templates.len();
    let mut parent = vec![None; n];
    let mut depth = vec![0u32; n];
    // A template's parent is made before it, so one pass in order settles
    // every depth; a second makes sure whatever the order.
    for _ in 0..2 {
        for (t, tpl) in c.plans.templates.iter().enumerate() {
            if let Some((pt, _)) = tpl.parent {
                parent[t] = Some(pt);
                depth[t] = depth[pt.index()] + 1;
            }
        }
    }
    let mut s = Stamp {
        c,
        g: TemplateGraph {
            ports: c
                .plans
                .templates
                .iter()
                .map(|t| vec![GraphNode::NONE; t.elems.len()])
                .collect(),
            n_ports: c
                .plans
                .templates
                .iter()
                .map(|t| vec![0; t.elems.len()])
                .collect(),
            parent,
            depth,
            stamped: vec![false; n],
            ..Default::default()
        },
        iface: FxMap::default(),
        index_stand_ins: Vec::new(),
        extend_stand_ins: HashMap::default(),
        stand_ins_done: false,
        picks: FxMap::default(),
        case_stand_ins: FxMap::default(),
        chosen_exprs: FxMap::default(),
        cases: FxMap::default(),
        ref_children: FxMap::default(),
        entry_in: FxMap::default(),
        extends: FxMap::default(),
        instances: Vec::new(),
        order: Vec::new(),
        pending: Vec::new(),
        collects: Vec::new(),
        point_lists: Vec::new(),
        point_copies: Vec::new(),
        elem_children: FxMap::default(),
        collected: FxMap::default(),
        collects_done: false,
        waiting: Vec::new(),
        rows_waiting: Vec::new(),
        graphs: c.plans.hold_a_graph(),
        picked: Vec::new(),
        row_of: FxMap::default(),
        copy_origin: FxMap::default(),
        entry_flags: Vec::new(),
        consts: crate::fx::HashMap::default(),
        missing: None,
        x: Arena::default(),
        instantiated: FxMap::default(),
        math_leaves: Default::default(),
        known_symbols: Default::default(),
        lowered: Vec::new(),
        share_math: false,
        origin: None,
        parents,
        failure: None,
        context: NodeId::NONE,
        walking: RefId::NONE,
        last_index: None,
        entry_watch: None,
        math_refs: FxSet::default(),
        watched_live: None,
        index_counts: None,
        indexed: FxMap::default(),
        indexed_placed: FxMap::default(),
        collects_begun: FxSet::default(),
        points_expanded: FxSet::default(),
        gathering: false,
        next_elem: false,
        next_pick: false,
        next_option: None,
        order_index: FxMap::default(),
        engine: None,
        need: None,
        walk_need: (Vec::new(), false),
        items: Items::default(),
    };
    // A node per port of every template stamped once, about the slots the
    // plans sealed, with a tenth to spare (the read nodes a reference makes
    // fit in it); `node` grows past it by an eighth rather than doubling,
    // since a load's heap peaks while the graph is held (#3021).
    let guess: usize = c
        .plans
        .templates
        .iter()
        .map(|t| t.sealed.n_slots as usize)
        .sum();
    let guess = guess + guess / 10;
    s.g.nodes.reserve_exact(guess);
    s.g.defs.reserve_exact(guess);
    s.stamp(TemplateId::new(0));
    s.resolve_all();
    s.finish();
    (s.g, s.failure)
}

/// How a stand-in chooses by an index from a value: the label of a read of
/// the index, that of a read of an item, and whether it names none.
#[derive(Clone, Copy)]
struct IndexBy<'a> {
    index_label: &'a [Coord],
    label: &'a [Coord],
    /// Whether it names no member.
    none: GraphNode,
    /// Whether it is the case shown, and no index.
    case: bool,
}

/// The stamping's state.
pub(super) struct Stamp<'c> {
    pub(super) c: CompiledRef<'c>,
    pub(super) g: TemplateGraph,
    /// Each interface stand-in, by (choice, position among the names used).
    pub(super) iface: FxMap<(ChoiceId, usize), u32>,
    /// Each stand-in for whichever item an index from a value names, with
    /// that index, the label of a read of it and that of a read of an item.
    pub(super) index_stand_ins: Vec<(u32, GraphNode, Label, Label)>,
    /// By an `extend` that names a component by an index from a value, the
    /// stand-in for whichever it is (`Expander::extend_stand_ins`).
    pub(super) extend_stand_ins: HashMap<(RefId, TemplateId), Option<Comp>>,
    /// Whether the stand-ins have their sources.
    pub(super) stand_ins_done: bool,
    /// Each whole pick's stand-in, by select.
    pub(super) picks: FxMap<ChoiceId, u32>,
    /// Each conditional content's stand-in for the case it shows, where
    /// each case shows one component of one type, by choice
    /// ([`Self::case_stand_in`]).
    pub(super) case_stand_ins: FxMap<ChoiceId, Option<u32>>,
    /// By the choose of what a cell indexes, a value of several symbolic
    /// maths (`$r[$k].m`), the choose of their expressions.
    pub(super) chosen_exprs: FxMap<GraphNode, GraphNode>,
    /// Each conditional content's cases, by (template, element).
    pub(super) cases: FxMap<(TemplateId, ElemId), Vec<u32>>,
    /// Each `$ref` child's component, by (template, child).
    pub(super) ref_children: FxMap<(TemplateId, RefChildId), u32>,
    /// What each element that extends one is a copy of, by (template,
    /// element), where it names one: for the attributes it keeps
    /// (`PlaceTree::attr`).
    pub(super) extends: FxMap<(TemplateId, ElemId), Comp>,
    /// Every component, in the order the stamping makes it.
    pub(super) order: Vec<Comp>,
    /// Every live element, in the order the stamping stamps it.
    pub(super) instances: Vec<(TemplateId, ElemId)>,
    /// The `$ref` children to place, in the order made, each with whether
    /// its path carries an index.
    pub(super) pending: Vec<(TemplateId, RefChildId, bool)>,
    /// The collects and point lists to expand, in the order stamped.
    pub(super) collects: Vec<(TemplateId, ElemId)>,
    pub(super) point_lists: Vec<(TemplateId, ElemId)>,
    /// Each made copy of a point list whose points are another's, and
    /// that list, as the build's `point_copies`.
    pub(super) point_copies: Vec<(u32, Comp, TemplateId)>,
    /// A collect's or point list's children, once expanded.
    pub(super) elem_children: FxMap<(TemplateId, ElemId), Vec<Comp>>,
    /// What each expanded collect gathered (its copies) and whether its
    /// count follows the counts of repeats.
    pub(super) collected: FxMap<(TemplateId, ElemId), Gathered>,
    /// Whether every collect has gathered.
    pub(super) collects_done: bool,
    /// The copies of a type with a list that wait for the collects: of an
    /// item a collect gathers, or of such a copy (`copies_gathered`).
    pub(super) waiting: Vec<(TemplateId, ElemId)>,
    /// The lists with an entry that names an item a collect gathers
    /// (`gathered_row_givers`).
    pub(super) rows_waiting: Vec<(TemplateId, ElemId)>,
    /// Whether the document has a graph, so a list's rows are drawn
    /// somewhere.
    pub(super) graphs: bool,
    /// The choices whose pick a `$ref` child names (`$s` of a select): the
    /// build hides the copy with the choice, so it reads its `hide`.
    pub(super) picked: Vec<Comp>,
    /// The list each made row is an entry of, and which (1-based).
    pub(super) row_of: FxMap<Comp, (Comp, usize)>,
    /// What each copy a collect made is a copy of.
    pub(super) copy_origin: FxMap<Comp, Comp>,
    /// The list each element that is an entry of one, a row as it stands,
    /// is in.
    pub(super) entry_in: FxMap<Comp, Comp>,
    /// Each flag a collect holds an entry it gathered by, with the
    /// entry's ports it spares ([`Plans::collect_flags`]).
    pub(super) entry_flags: Vec<(Comp, GraphNode, Vec<u16>)>,
    /// One node per constant an operator or a hold reads, by its bits:
    /// hashed in full, since a whole number's bits end in zeros, which a
    /// multiplying hash keeps.
    pub(super) consts: crate::fx::HashMap<u64, GraphNode>,
    /// The one node holding the missing value.
    pub(super) missing: Option<GraphNode>,
    /// The math stamped, its leaves nodes (the build's arena).
    pub(super) x: Arena<GraphNode>,
    /// Each expression class instantiated, by template.
    pub(super) instantiated: FxMap<(ExprId, TemplateId), ExprId>,
    /// The cell leaves of `x` that read a value that is math, or a text,
    /// where a coordinate may read one (`Plans::coord_maths`).
    pub(super) math_leaves: crate::compile::ir::expr::ExprSet,
    /// Whether each node asked holds a symbolic number, or may
    /// (`holds_symbol`).
    pub(super) known_symbols: crate::fx::HashMap<GraphNode, bool>,
    /// Each node of `x` lowered, to its node; NONE before it is.
    pub(super) lowered: Vec<GraphNode>,
    /// Whether the element whose ports are being stamped shares its math.
    pub(super) share_math: bool,
    /// Where the math value of the definition just made comes from, until
    /// the node it defines takes it.
    pub(super) origin: Option<MathOrigin>,
    /// Whether to record each component's parent.
    pub(super) parents: bool,
    /// The first failure the stamping met, an element that cannot be
    /// built, with the element it boxes; the stamping goes on, but the compile boxes
    /// and starts again.
    pub(super) failure: Option<Failure>,
    /// The node of the element being stamped, which a failure boxes.
    pub(super) context: NodeId,
    /// The plan being walked, which a failure shows.
    pub(super) walking: RefId,
    /// The index node an entry of a list was last chosen by, with how
    /// many entries it chose among.
    pub(super) last_index: Option<(GraphNode, usize)>,
    /// The `$ref` children that name a math held as a number, and their
    /// copies (`RefPlan::names_a_math`).
    pub(super) math_refs: FxSet<u32>,
    /// While [`Stamp::present`] walks a reference: whether each entry it
    /// takes exists.
    pub(super) entry_watch: Option<Vec<walk::Present>>,
    /// The live length of the list whose entry it takes first.
    pub(super) watched_live: Option<GraphNode>,
    /// While [`Stamp::present`] walks a reference: the counts of what it
    /// indexes, where they are no constant.
    pub(super) index_counts: Option<Vec<GraphNode>>,
    /// The indexed `$ref` children still to be placed: after the collects,
    /// or as a collect that gathers one reaches it (`place_indexed`).
    pub(super) indexed: FxMap<u32, (TemplateId, RefChildId)>,
    /// Those a collect placed, with the reference and its template.
    pub(super) indexed_placed: FxMap<u32, (RefId, TemplateId)>,
    /// The collects whose expansion has begun.
    pub(super) collects_begun: FxSet<(TemplateId, ElemId)>,
    /// The point lists expanded.
    pub(super) points_expanded: FxSet<(TemplateId, ElemId)>,
    /// Whether the collects are being expanded: an index into one, or into
    /// a point list, still to be expanded expands it.
    pub(super) gathering: bool,
    /// Whether the step after the one being walked names an element: a
    /// pick of a select of one option then enters that option (#3894).
    pub(super) next_elem: bool,
    /// Whether the step after the one being walked is a pick: an interface
    /// name of a select of one option then names its element there, a
    /// select whose pick it is (#3894).
    pub(super) next_pick: bool,
    /// The option template the step after a pick names
    /// ([`Step::InOption`]), if it names one.
    pub(super) next_option: Option<TemplateId>,
    /// Each component's position in `order`, which an unnamed one is
    /// shown by.
    pub(super) order_index: FxMap<Comp, u32>,
    /// An engine of the stamping's own, to parse math text as a
    /// build parses it; made when first needed.
    pub(super) engine: Option<crate::sym::Engine>,
    /// The need of the last walk resolved, which the reads it makes
    /// carry (`label`); None for a stable one.
    pub(super) need: Option<u32>,
    /// The walk being resolved: its conditions so far, and whether it
    /// went through a cell index.
    pub(super) walk_need: (Vec<Cond>, bool),
    /// The items the walk being resolved names by an iteration's position.
    pub(super) items: Items,
}

/// Where a component a collect gathers can come among all it gathers, from
/// the cases and the iterations before it.
#[derive(Clone, Copy)]
pub(super) struct Place {
    /// How many at least come before it.
    least: usize,
    /// How many at most do; None where iterations make as many as they do.
    most: Option<usize>,
}

impl Place {
    /// Whether it always has `at` before it.
    fn is_at(self, at: usize) -> bool {
        self.least == at && self.most == Some(at)
    }

    /// Whether it can have `at` before it.
    pub(super) fn can_be(self, at: usize) -> bool {
        self.least <= at && self.most.is_none_or(|most| at <= most)
    }
}

/// What a collect gathers, as it is found.
#[derive(Default)]
pub(super) struct Gathering {
    pub(super) found: Vec<Comp>,
    /// Where each of `found` can come.
    pub(super) places: Vec<Place>,
    /// The cases what it gathers sits in, by whether each is shown.
    pub(super) gates: Vec<GraphNode>,
    /// The counts of what an indexed reference it gathers indexes.
    pub(super) counts: Vec<GraphNode>,
    /// How many every build has gathered so far, at least.
    pub(super) sure: usize,
    /// Whether a build may have more so far than were found, or in another
    /// order: after iterations or picks.
    pub(super) any_order: bool,
}

impl Gathering {
    pub(super) fn take(&mut self, k: Comp) {
        self.places.push(Place {
            least: self.sure,
            most: (!self.any_order).then_some(self.found.len()),
        });
        self.found.push(k);
        self.sure += 1;
    }

    pub(super) fn gate(&mut self, shown: GraphNode) {
        if !self.gates.contains(&shown) {
            self.gates.push(shown);
        }
    }
}

/// What a collect gathered.
#[derive(Clone)]
pub(super) struct Gathered {
    pub(super) copies: Vec<Comp>,
    /// Where each of `copies` can come.
    pub(super) places: Vec<Place>,
    /// Whether how many it gathers follows a count or a case.
    pub(super) follows: bool,
    /// The counts and cases it follows.
    pub(super) counts: Vec<GraphNode>,
}

impl Gathered {
    /// Whether every build gathers each of `copies`, in order.
    pub(super) fn fixed(&self) -> bool {
        !self.follows && (self.places.iter().enumerate()).all(|(i, p)| p.is_at(i))
    }
}

/// How many of a component's children in the graph a build has.
pub(super) enum Held {
    All,
    /// One iteration, standing for at least this many.
    Iterations(usize),
    /// Cases, no more than one of them shown, and always one if `one_shown`.
    Cases {
        one_shown: bool,
    },
    /// The options of a select, in the order picked.
    Picks,
    /// What another collect gathers, as many as it does.
    Unknown,
}

/// What a walk names by an iteration's position among things written one by
/// one (a collect's), where one iteration stands for all.
#[derive(Default)]
pub(super) struct Items {
    /// The one to walk to instead of the iteration's own, each in turn
    /// (`Stamp::over_items`).
    pub(super) at: Option<usize>,
    /// How many the walk named one of.
    pub(super) count: usize,
}

/// Stamping: every live template stamped once in the abstract, a node per port,
/// and the graph's nodes, labels and sources read back.
impl<'c> Stamp<'c> {
    /// A new node.
    pub(super) fn node(&mut self, template: TemplateId, kind: NodeKind) -> GraphNode {
        let len = self.g.nodes.len();
        if len == self.g.nodes.capacity() {
            let more = (len / 8).max(1);
            self.g.nodes.reserve_exact(more);
            self.g.defs.reserve_exact(more);
        }
        let n = GraphNode::from_index(len);
        self.g.nodes.push(Node { template, kind });
        self.g.defs.push(Def::Unset);
        n
    }

    /// Record `error`, with the element being stamped, when it is the
    /// first.
    pub(super) fn fail(&mut self, error: Error) {
        if self.failure.is_none() {
            let node = (!self.context.is_none()).then_some(self.context);
            // Stamping no element, one is made from a reference: that.
            let node = node.or_else(|| {
                let p = (self.walking != RefId::NONE)
                    .then(|| self.c.plans.refs[self.walking.index()].node)?;
                (p != NodeId::NONE && self.c.dast.kind(p) == crate::dast::NodeKind::Macro)
                    .then_some(p)
            });
            self.failure = Some(Failure { error, node });
        }
    }

    /// How the plan being walked is shown in an error.
    pub(super) fn display(&self) -> String {
        self.c.ref_display(self.walking)
    }

    /// How component `c` is shown in an error: its name, or its tag and
    /// its position in `order`.
    pub(super) fn comp_label(&self, c: Comp) -> String {
        if let Comp::Elem(t, e) = c {
            let row = self.c.plans.templates[t.index()].row(e);
            if row.name != StrId::NONE {
                return self.c.dast.strings.get(row.name).trim().to_string();
            }
            // The repeat over a select's picks is that select, to an author.
            if row.node.is_none() && row.component_type == ComponentType::repeat_over_picks() {
                return "<select>".to_string();
            }
        }
        // What stands for the cases of a conditional is the first's, to an
        // author.
        if let Comp::Made(w) = c
            && let MadeKind::StandIn { members } = &self.g.made[w as usize].kind
            && let Some(&first) = members.first()
        {
            return self.comp_label(first);
        }
        format!(
            "<{}>#{}",
            self.component_type(c).tag(),
            self.order_index[&c]
        )
    }

    /// Define node `n` as `def`.
    pub(super) fn set(&mut self, n: GraphNode, def: Def) {
        self.g.defs[n.index()] = def;
    }

    /// A node in template `t` defined as `def`, which no component holds.
    pub(super) fn value(&mut self, t: TemplateId, def: Def) -> GraphNode {
        let n = self.node(t, NodeKind::Read);
        self.set(n, def);
        n
    }

    /// A node in template `t` holding operator `spec` over `inputs`.
    pub(super) fn op(&mut self, t: TemplateId, spec: OpSpec, inputs: Vec<GraphNode>) -> GraphNode {
        self.value(t, Def::op(GraphOp::Spec(spec), inputs))
    }

    /// The read `u -> v` carries `label` when that is not the identity,
    /// and the need of the walk that made it, if it has one (every read a
    /// walk makes is labelled, so this is where it is known).
    pub(super) fn label(&mut self, u: GraphNode, v: GraphNode, label: &[Coord]) {
        if label.iter().any(|&c| c != Coord::Keep(0)) {
            self.g.labels.insert((u, v), label.to_vec());
        }
        if let Some(k) = self.need {
            self.g.read_needs.insert((u, v), k);
        }
    }

    /// The one node holding constant `v`, which operators and holds read.
    pub(super) fn constant(&mut self, v: f64) -> GraphNode {
        if let Some(&n) = self.consts.get(&v.to_bits()) {
            return n;
        }
        let n = self.value(TemplateId::new(0), Def::Const(Known::of(v)));
        self.consts.insert(v.to_bits(), n);
        n
    }

    /// The one node holding the missing value: what a reference with no
    /// referent names.
    pub(super) fn missing(&mut self) -> GraphNode {
        if let Some(n) = self.missing {
            return n;
        }
        let n = self.value(
            TemplateId::new(0),
            Def::Const(Known::of(crate::program::MISSING)),
        );
        self.missing = Some(n);
        n
    }

    /// `node`, or the missing value for none.
    pub(super) fn or_missing(&mut self, node: Option<GraphNode>) -> GraphNode {
        match node {
            Some(n) => n,
            None => self.missing(),
        }
    }

    /// What reads `inputs` in template `t` without its value mattering (a
    /// stand-in for every option, a count over its repeats' counts), read
    /// as such: one input through `Copy`, more through a chain of `Max`.
    /// Both land a request on an input, as the build's pick does, so the
    /// refuse analysis does not drop a request on a stand-in for one option.
    pub(super) fn reading(&mut self, inputs: &[GraphNode], t: TemplateId) -> Def {
        match inputs {
            [] => unreachable!("a stand-in reads something"),
            [x] => Def::op(GraphOp::Spec(OpSpec::Copy), vec![*x]),
            [rest @ .., last] => {
                let acc = rest[1..]
                    .iter()
                    .fold(rest[0], |acc, &x| self.op(t, OpSpec::Max, vec![acc, x]));
                Def::op(GraphOp::Spec(OpSpec::Max), vec![acc, *last])
            }
        }
    }

    /// Every node's reads, from its definitions, once every node has them.
    fn finish(&mut self) {
        let g = &mut self.g;
        let mut later: FxMap<GraphNode, Vec<usize>> = FxMap::default();
        for (i, (n, _)) in g.later.iter().enumerate() {
            later.entry(*n).or_default().push(i);
        }
        let mut start = Vec::with_capacity(g.defs.len() + 1);
        let mut list = Vec::with_capacity(g.defs.len() * 2);
        for (n, def) in g.defs.iter().enumerate() {
            start.push(list.len() as u32);
            list.extend_from_slice(def.reads());
            for &i in later.get(&GraphNode::from_index(n)).into_iter().flatten() {
                list.extend_from_slice(g.later[i].1.reads());
            }
        }
        start.push(list.len() as u32);
        g.read_start = start;
        g.read_list = list;
        if let Some(failure) = self.gathers_itself() {
            self.failure.get_or_insert(failure);
            return;
        }
        self.place_comps();
    }

    /// The references on a loop through one of `starts`: one reaches
    /// another written in what it names, its attributes too. Each is read
    /// by its name, one the document writes once; none where no loop is
    /// found.
    fn references_around(&self, starts: &[NodeId]) -> Vec<NodeId> {
        use crate::dast::NodeKind;
        let d = self.c.dast;
        // Each name written once in the document, with its element.
        let mut named: FxMap<&str, Option<NodeId>> = FxMap::default();
        for n in (0..d.len() as u32).map(NodeId::new) {
            if d.kind(n) != NodeKind::Element {
                continue;
            }
            let Some(a) = d.attr_peek(n, "name") else {
                continue;
            };
            if let [t] = d.attr_children(a)
                && d.kind(*t) == NodeKind::Text
            {
                named
                    .entry(d.str(*t).trim())
                    .and_modify(|e| *e = None)
                    .or_insert(Some(n));
            }
        }
        // What each macro of one name names, an index after it or not.
        let mut names: FxMap<NodeId, NodeId> = FxMap::default();
        for m in (0..d.len() as u32).map(NodeId::new) {
            if let [part] = d.macro_path(m)
                && let Some(Some(x)) = named.get(d.strings.get(*part).trim())
            {
                names.insert(m, *x);
            }
        }
        // The macros written in `n`, its attributes and what it holds.
        let within = |n: NodeId| -> Vec<NodeId> {
            let mut out = Vec::new();
            let mut todo = vec![n];
            while let Some(k) = todo.pop() {
                if out.len() > 4096 {
                    break;
                }
                match d.kind(k) {
                    NodeKind::Macro => out.push(k),
                    NodeKind::Element => {
                        todo.extend(d.attrs(k).flat_map(|a| d.attr_children(a).iter().copied()));
                        todo.extend(d.children(k).iter().copied());
                    }
                    _ => {}
                }
            }
            out
        };
        let next = |m: NodeId| names.get(&m).map(|&x| within(x)).unwrap_or_default();
        // Those reached from each start that reach it back.
        let mut marks = Vec::new();
        for &start in starts.iter().filter(|&&s| d.kind(s) == NodeKind::Macro) {
            let mut from: FxMap<NodeId, NodeId> = FxMap::default();
            let mut todo = vec![start];
            let mut seen = crate::fx::HashSet::default();
            seen.insert(start);
            let mut back = None;
            while let Some(m) = todo.pop() {
                for k in next(m) {
                    if k == start {
                        back = Some(m);
                        break;
                    }
                    if seen.insert(k) {
                        from.insert(k, m);
                        todo.push(k);
                    }
                }
                if back.is_some() {
                    break;
                }
            }
            let mut at = back;
            marks.push(start);
            while let Some(m) = at.filter(|&m| m != start) {
                marks.push(m);
                at = from.get(&m).copied();
            }
            if back.is_none() {
                return Vec::new();
            }
        }
        marks.order();
        marks.dedup();
        marks
    }

    /// The failure at a collect that gathers what holds it (a `<collect
    /// componentType="row">` in a table in one of those rows): a copy
    /// holds copies of what its original does, the collect's again among
    /// them, without end (NAMES-1.7).
    fn gathers_itself(&self) -> Option<Failure> {
        let whole = |c: Comp| self.component_type(c).def().flags.gathered_whole;
        // From copy to copy, through what each holds.
        let mut done: crate::fx::HashSet<Comp> = Default::default();
        for &start in self.copy_origin.keys().filter(|&&c| whole(c)) {
            // Each component on the way down, with what of it is left.
            let mut path: Vec<(Comp, Vec<Comp>)> = Vec::new();
            let mut next = Some(start);
            loop {
                if let Some(c) = next.take() {
                    if let Some(from) = path.iter().position(|&(x, _)| x == c) {
                        // A bare reference to a collect stands for it.
                        let on_loop: Vec<&Elem> = (path[from..].iter().rev())
                            .filter_map(|&(x, _)| match x {
                                Comp::Made(m) => self.g.made[m as usize].gathers_of,
                                x => Some(x),
                            })
                            .filter_map(|x| match x {
                                Comp::Elem(t, e) => Some(self.c.plans.templates[t.index()].row(e)),
                                Comp::Made(_) => None,
                            })
                            .collect();
                        let row = (on_loop.iter())
                            .find(|r| matches!(r.body, Body::Collect { .. }))
                            .or(on_loop.first());
                        let label = row.map_or_else(String::new, |r| elem_label(self.c.dast, r));
                        let node = row.map(|r| r.node).filter(|&n| n != NodeId::NONE);
                        // An error at each reference on the loop, where
                        // it can be told (DIAGNOSTICS-2.5, #5130).
                        let froms: Vec<NodeId> = (on_loop.iter())
                            .filter(|r| matches!(r.body, Body::Collect { .. }))
                            .filter(|r| r.node != NodeId::NONE)
                            .filter_map(|r| self.c.dast.attr_peek(r.node, "from"))
                            .flat_map(|a| self.c.dast.attr_children(a).iter().copied())
                            .collect();
                        let marks = self.references_around(&froms);
                        return Some(Failure {
                            error: if marks.is_empty() {
                                Error::Cycle(label)
                            } else {
                                Error::CycleAt {
                                    label,
                                    marks,
                                    boxes: Vec::new(),
                                }
                            },
                            node,
                        });
                    }
                    if done.insert(c) {
                        let mut kids = self.children(c);
                        if whole(c)
                            && let Some(&of) = self.copy_origin.get(&c)
                        {
                            kids.extend(self.children(of));
                        }
                        path.push((c, kids));
                    }
                }
                let Some((_, left)) = path.last_mut() else {
                    break;
                };
                next = left.pop();
                if next.is_none() {
                    path.pop();
                }
            }
        }
        None
    }

    /// Every component, with where it is placed: rendered when the walk
    /// from the document root reaches it through what renders (a graph's
    /// parts only inside a graph), and under a sticky group or not, as
    /// [`ComponentTable::placement`](crate::ComponentTable::placement) finds them.
    fn place_comps(&mut self) {
        use crate::components::Renders;
        let mut placed: FxMap<Comp, (bool, bool)> = FxMap::default();
        let mut in_graphs: crate::fx::HashSet<Comp> = Default::default();
        let mut as_value: FxMap<Comp, bool> = FxMap::default();
        let root = self.root_children(TemplateId::new(0))[0];
        let mut stack = vec![(root, false, false, false)];
        let mut apart = false;
        loop {
            let Some((c, in_graph, notation, sticky)) = stack.pop() else {
                if std::mem::replace(&mut apart, true) {
                    break;
                }
                // Then the labels of those drawn that hold them apart.
                for &c in &self.order {
                    let Comp::Elem(t, e) = c else { continue };
                    let ty = self.component_type(c);
                    // (A chart's series is read by the view, and placed below.)
                    if !placed.contains_key(&c) && !ty.def().flags.read_by_view
                        || ty.structure_kind().is_some()
                    {
                        continue;
                    }
                    let tpl = &self.c.plans.templates[t.index()];
                    for k in &tpl.row(e).children {
                        if let Child::Elem(x) = *k
                            && tpl.row(x).component_type.drawn_apart(ty)
                            && !placed.contains_key(&Comp::Elem(t, x))
                        {
                            stack.push((Comp::Elem(t, x), in_graphs.contains(&c), false, false));
                        }
                    }
                }
                continue;
            };
            let ty = self.component_type(c);
            match ty.renders() {
                // One the view reads for its parent: placed, its parts not.
                Renders::Never if ty.def().flags.read_by_view => {
                    placed.insert(c, (true, sticky));
                    continue;
                }
                Renders::Never if !ty.def().flags.drawn_by_parent => continue,
                Renders::InGraph | Renders::InGraphAlone if !in_graph => {
                    if ty.def().flags.value_in_text {
                        as_value.insert(c, true);
                    }
                    continue;
                }
                _ => {}
            }
            placed.insert(c, (true, sticky));
            if in_graph && !notation {
                in_graphs.insert(c);
            }
            if (!in_graph || notation) && ty.def().flags.value_in_text {
                as_value.insert(c, true);
            }
            // Its children are parts it draws.
            if ty.renders() == Renders::InGraphAlone {
                continue;
            }
            // Math notation holds what a graph draws, by its value.
            let notation = notation || ty.is_notation();
            let in_graph = in_graph || ty.graph_bounds().is_some() || notation;
            let sticky = sticky || ty.is_sticky_group();
            for k in self.children(c) {
                stack.push((k, in_graph, notation, sticky));
            }
            // A collect's copy of a container holds copies of what its
            // original does, which the build makes: they are drawn, reading
            // the original's, though it may be in a `<setup>`.
            if ty.def().flags.gathered_whole
                && let Some(&of) = self.copy_origin.get(&c)
            {
                for k in self.children(of) {
                    stack.push((k, in_graph, notation, sticky));
                }
            }
        }
        let order = std::mem::take(&mut self.order);
        // One its parent holds apart from its children (a chart's
        // `<shortDescription>`) is read there too, as `placement` has it.
        for &c in &order {
            let Comp::Elem(t, e) = c else { continue };
            let tpl = &self.c.plans.templates[t.index()];
            for k in &tpl.row(e).children {
                if let Child::Elem(x) = *k
                    && tpl.row(x).component_type.def().flags.read_by_view
                    && !self.children(c).contains(&Comp::Elem(t, x))
                {
                    placed.insert(Comp::Elem(t, x), (true, false));
                }
            }
        }
        self.view_reads_echoes(&placed, &as_value);
        let mut parent: FxMap<Comp, u32> = FxMap::default();
        if self.parents {
            let at: FxMap<Comp, u32> = order
                .iter()
                .enumerate()
                .map(|(i, &c)| (c, i as u32))
                .collect();
            for &c in &order {
                for k in self.children(c) {
                    parent.insert(k, at[&c]);
                }
                // Its elements written where it reads a value (ADR 0113),
                // which it does not draw.
                if let Comp::Elem(t, e) = c {
                    let tpl = &self.c.plans.templates[t.index()];
                    for k in &tpl.row(e).children {
                        if let Child::Elem(x) = *k
                            && tpl.row(x).is_value()
                        {
                            parent.insert(Comp::Elem(t, x), at[&c]);
                        }
                    }
                }
                if let Comp::Made(m) = c
                    && let Some(owner) = self.g.made[m as usize].owner
                {
                    parent.insert(c, at[&owner]);
                }
            }
        }
        let comps = order
            .into_iter()
            .map(|c| {
                let (rendered, in_sticky) = placed.get(&c).copied().unwrap_or_default();
                let n_public = self.n_public(c);
                GraphComp {
                    own_entry: self.shape(c).own,
                    component_type: self.component_type(c),

                    base: if n_public == 0 {
                        GraphNode::NONE
                    } else {
                        self.slot(c, 0)
                    },
                    n_public: n_public as u32,
                    n_ports: match c {
                        Comp::Elem(t, e) => self.g.n_ports[t.index()][e.index()],
                        Comp::Made(_) => n_public as u32,
                    },
                    rendered,
                    in_graph: in_graphs.contains(&c),
                    as_value: as_value.get(&c).copied().unwrap_or(false),
                    in_sticky,
                    parent: parent.get(&c).copied().unwrap_or(u32::MAX),
                    elem: match c {
                        Comp::Elem(t, e) => Some((t, e)),
                        Comp::Made(_) => None,
                    },
                }
            })
            .collect();
        self.g.comps = comps;
    }

    /// The view reads the echoes of what is drawn whose attribute the
    /// document writes with a reference (`Plans::gives_setting`).
    fn view_reads_echoes(
        &mut self,
        placed: &FxMap<Comp, (bool, bool)>,
        as_value: &FxMap<Comp, bool>,
    ) {
        let plans = self.c.plans;
        if plans.given_settings.is_empty() {
            return;
        }
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            let c = Comp::Elem(t, e);
            // One boxed after it was planned has none of its ports.
            if self.component_type(c).plays(Role::Refused) {
                continue;
            }
            for op in self.component_type(c).echoed_settings() {
                if let Some(port) = plans.echo_port(t, e, op) {
                    let echo = self.g.port(t, e, port);
                    if !matches!(self.g.defs[echo.index()], Def::Const(_)) {
                        self.g.view_reads.push(echo);
                    }
                }
            }
            let ty = self.component_type(c);
            // One in no table is read through a copy of what writes it too,
            // drawn or not (`Document::attr_through`).
            for (op, row) in crate::components::derived::echoes_of(ty) {
                if plans.gives_setting(row.name)
                    && let Some(port) = plans.echo_port(t, e, op)
                {
                    let echo = self.g.port(t, e, port);
                    self.g.view_reads.push(echo);
                }
            }
            if !placed.contains_key(&c) && !as_value.contains_key(&c) {
                continue;
            }
            for pi in
                (0..self.n_public(c)).filter(|&pi| ty.echoes_setting(pi, &plans.given_settings))
            {
                let echo = self.slot(c, pi);
                self.g.view_reads.push(echo);
            }
        }
    }

    /// Ports for element `e` of template `t`: `n` new nodes.
    pub(super) fn element_ports(&mut self, t: TemplateId, e: ElemId, n: usize) {
        let base = GraphNode::from_index(self.g.nodes.len());
        for port in 0..n {
            self.node(
                t,
                NodeKind::Port {
                    elem: e,
                    port: port as u32,
                },
            );
        }
        self.g.ports[t.index()][e.index()] = base;
        self.g.n_ports[t.index()][e.index()] = n as u32;
    }

    /// A made component of `component_type` in template `t` with `n`
    /// ports, each reading nothing yet.
    pub(super) fn make(
        &mut self,
        component_type: ComponentType,
        t: TemplateId,
        n: usize,
        kind: MadeKind,
    ) -> u32 {
        let m = self.g.made.len() as u32;
        self.order_index
            .insert(Comp::Made(m), self.order.len() as u32);
        self.order.push(Comp::Made(m));
        let base = GraphNode::from_index(self.g.nodes.len());
        for port in 0..n {
            self.node(
                t,
                NodeKind::Made {
                    made: m,
                    port: port as u32,
                },
            );
        }
        self.g.made.push(Made {
            component_type,
            template: t,
            base,
            n_public: n,
            kind,
            children: Vec::new(),
            owner: None,
            placed_in: None,
            gathers_of: None,
        });
        m
    }

    /// Stamp template `t`: its live elements' ports, then per element the
    /// templates its body stamps, a choice's cases and stand-ins, and its
    /// `$ref` children; then the template's own `$ref` children.
    fn stamp(&mut self, t: TemplateId) {
        self.g.stamped[t.index()] = true;
        let c = self.c;
        let tpl = c.plans.templates[t.index()].view();
        for e in ElemId::below(tpl.elems.len()) {
            if tpl.is_dead(e) {
                continue;
            }
            let (row, plan) = (tpl.row(e), tpl.plan(e));
            // A copy of a type with a list takes its ports, as many as its
            // referent has, when its referent is known (`place_list_copies`).
            let n = match plan.list {
                ListLen::AsReferent => 0,
                _ => plan.props.len().max(row.component_type.prop_defs().len()),
            };
            self.element_ports(t, e, n);
            self.instances.push((t, e));
            self.order_index
                .insert(Comp::Elem(t, e), self.order.len() as u32);
            self.order.push(Comp::Elem(t, e));
        }
        for e in ElemId::below(tpl.elems.len()) {
            if tpl.is_dead(e) {
                continue;
            }
            let row = tpl.row(e);
            match row.body {
                Body::Repeat { template } => {
                    self.stamp(template);
                    self.g.repeats.push((t, e));
                }
                Body::Choice(cid) => self.choice(t, e, cid),
                Body::Collect { .. } => self.collects.push((t, e)),
                _ if row.component_type.holds_list_points()
                    && tpl.plan(e).points_from_elsewhere(row.copy) =>
                {
                    self.point_lists.push((t, e))
                }
                Body::Plain => self.ref_children_of(t, Some(e), &row.children),
            }
        }
        self.ref_children_of(t, None, &tpl.children);
        // The reference sites that stand in the template, in no element's
        // children: placed as its `$ref` children are, so one that cannot
        // be built is boxed as one written there would be (ADR 0120).
        let sites: Vec<Child> = tpl.sites.iter().map(|s| s.child.clone()).collect();
        self.ref_children_of(t, None, &sites);
    }

    /// The `$ref` children among `children` of template `t`, those of its
    /// element `of` or its own: each a component placed once its reference
    /// resolves, or a box.
    fn ref_children_of(&mut self, t: TemplateId, of: Option<ElemId>, children: &[Child]) {
        for child in children {
            let Child::Macro(id) = child else { continue };
            let tpl = &self.c.plans.templates[t.index()];
            let has_index = tpl.ref_children[id.index()].has_index;
            let (component_type, placed) = match tpl.tables.ref_child_plans[id.index()] {
                // Of no type until it resolves; the root stands in.
                RefChildPlan::Ref(_) => (Role::Root.ty(), false),
                RefChildPlan::Boxed | RefChildPlan::Unplanned => (Role::Refused.ty(), true),
            };
            let m = self.make(component_type, t, 0, MadeKind::Alias);
            self.g.made[m as usize].placed_in = of;
            self.ref_children.insert((t, *id), m);
            if let RefChildPlan::Ref(p) = tpl.tables.ref_child_plans[id.index()]
                && self.c.plans.refs[p.index()].names_a_math(self.c.dast)
            {
                self.math_refs.insert(m);
            }
            if !placed {
                self.pending.push((t, *id, has_index));
            }
        }
    }

    /// Choice `cid`, element `e` of template `t`: every branch stamped, a
    /// conditional content's cases, and a stand-in per interface name a
    /// reference uses, which reads that name's element in every branch
    /// once every port exists (`choice_sources`).
    fn choice(&mut self, t: TemplateId, e: ElemId, cid: ChoiceId) {
        let def = &self.c.plans.choices[cid.index()];
        let (reactive, branches) = (def.reactive, def.branches.clone());
        // A select whose count a value gives picks as many as the value is
        // once built (`Structure::lengths`).
        if !reactive
            && def.num_to_select.is_none()
            && let Some(pi) = self.component_type(Comp::Elem(t, e)).prop_index("numItems")
        {
            let count = self.g.port(t, e, pi);
            self.g.view_reads.push(count);
        }
        // An option's weight its scope decides is read once built
        // (`Structure::weights`).
        for i in 0..def.weights_at.len() {
            let port = num_to_select_port(self.component_type(Comp::Elem(t, e))) + 1 + i;
            if port < self.g.n_ports[t.index()][e.index()] as usize {
                let weight = self.g.port(t, e, port);
                self.g.view_reads.push(weight);
            }
        }
        let mut cases = Vec::new();
        for b in branches {
            if reactive {
                let n = Role::Case.ty().prop_defs().len();
                let case = self.make(Role::Case.ty(), t, n, MadeKind::Case);
                // The flags that hold it: nothing holds a made case (ADR
                // 0087).
                for k in 0..crate::components::HOLD_PROPS.len() {
                    let Some(at) = Role::Case.ty().hold_prop(k) else {
                        continue;
                    };
                    let flag = self.slot(Comp::Made(case), at);
                    self.set(flag, Def::Const(Known::of(0.0)));
                }
                // Nor does it have a style of its own (ADR 0126).
                if let Some(at) = Role::Case.ty().style_prop() {
                    let style = self.slot(Comp::Made(case), at);
                    self.set(style, Def::Const(Known::of(f64::NAN)));
                }
                // Its `hide`, which every type has (ADR 0133): not given.
                if let Some(at) = Role::Case.ty().prop_index("hide") {
                    let hide = self.slot(Comp::Made(case), at);
                    self.set(hide, Def::Const(Known::of(f64::NAN)));
                }
                // `active`: whether the choice is this case's position.
                let active = Role::Case.ty().gate_prop().expect("a case is a gate");
                let active = self.slot(Comp::Made(case), active);
                let choice = self
                    .component_type(Comp::Elem(t, e))
                    .choice_prop()
                    .expect("a reactive choice has its choice");
                let choice = self.g.port(t, e, choice);
                let pos = self.constant((cases.len() + 1) as f64);
                self.set(
                    active,
                    Def::op(GraphOp::Spec(OpSpec::Eq), vec![choice, pos]),
                );
                cases.push(case);
                self.stamp(b);
                self.g.made[case as usize].children = self.root_children(b);
            } else {
                self.stamp(b);
            }
        }
        if reactive {
            self.cases.insert((t, e), cases);
        }
        let def = &self.c.plans.choices[cid.index()];
        for (u, name) in def.used.iter().enumerate() {
            let (component_type, elems) = &def.iface[name];
            let members: Vec<Comp> = def
                .branches
                .iter()
                .zip(elems)
                .filter(|&(&b, &m)| !self.c.plans.templates[b.index()].is_dead(m))
                .flat_map(|(&b, &m)| self.picked_members(b, m))
                .collect();
            let w = self.stand_in(*component_type, t, members, Some(Comp::Elem(t, e)));
            self.iface.insert((cid, u), w);
        }
    }

    /// What element `m` of template `b` is as a member of a branch
    /// interface: itself, or, for a `<select>` that picks one or a
    /// `<conditionalContent>`, the one component each of
    /// its options holds or cases shows, any of which it may stand for
    /// (CHOICES-1.5).
    fn picked_members(&self, b: TemplateId, m: ElemId) -> Vec<Comp> {
        let row = self.c.plans.templates[b.index()].row(m);
        if let Body::Choice(cid) = row.body {
            let def = &self.c.plans.choices[cid.index()];
            let one_each = def.reactive || def.num_to_select == Some(1);
            if one_each {
                let ones: Option<Vec<ElemId>> = def
                    .branches
                    .iter()
                    .map(|&o| self.c.plans.shown_in_branch(o))
                    .collect();
                if let Some(ones) = ones {
                    return def
                        .branches
                        .iter()
                        .zip(ones)
                        .flat_map(|(&o, x)| self.picked_members(o, x))
                        .collect();
                }
            }
        }
        vec![Comp::Elem(b, m)]
    }

    /// A stand-in of `component_type` in template `t` for `members`, with
    /// as many ports as the most any of them has public, reading nothing
    /// yet.
    pub(super) fn stand_in(
        &mut self,
        component_type: ComponentType,
        t: TemplateId,
        members: Vec<Comp>,
        owner: Option<Comp>,
    ) -> u32 {
        let of: Vec<_> = (members.iter())
            .map(|&m| (self.shape(m), self.n_public(m)))
            .collect();
        let n = ListShape::new(component_type, None).stand_in_props(&of);
        let first = members.first().copied();
        let w = self.make(component_type, t, n, MadeKind::StandIn { members });
        self.g.made[w as usize].owner = owner;
        if let Some(first) = first.filter(|&m| self.component_type(m) == component_type) {
            self.copy_shape(Comp::Made(w), first);
        }
        w
    }

    /// What conditional content `c` shows, read as a value: a stand-in
    /// choosing, by its choice, among the one component each case shows,
    /// all of one type (CHOICES-1.8, #3822). None for anything else, or
    /// where a case shows none or several, or types differ.
    pub(super) fn case_stand_in(&mut self, c: Comp) -> Option<Comp> {
        let Comp::Elem(t, e) = c else { return None };
        let Body::Choice(cid) = self.c.plans.templates[t.index()].row(e).body else {
            return None;
        };
        let def = &self.c.plans.choices[cid.index()];
        if !def.reactive || def.branches.iter().any(|&b| self.c.text_beside_shown(b)) {
            return None;
        }
        if let Some(&w) = self.case_stand_ins.get(&cid) {
            return w.map(Comp::Made);
        }
        let members: Option<Vec<Comp>> = (def.branches.iter())
            .map(|&b| self.c.plans.shown_in_branch(b).map(|x| Comp::Elem(b, x)))
            .collect();
        let w = members.and_then(|members| {
            let ty = self.component_type(*members.first()?);
            // A case showing a choice: none (as the build has it).
            let choice_in = |m: Comp| {
                matches!(m, Comp::Elem(b, x)
                if matches!(self.c.plans.templates[b.index()].row(x).body, Body::Choice(_)))
            };
            if members
                .iter()
                .any(|&m| self.component_type(m) != ty || choice_in(m))
            {
                return None;
            }
            let choice = self.component_type(c).choice_prop()?;
            let choice = self.g.port(t, e, choice);
            let w = self.stand_in(ty, t, members, Some(c));
            self.stand_in_sources(w, Some(choice), None);
            Some(w)
        });
        self.case_stand_ins.insert(cid, w);
        w.map(Comp::Made)
    }

    /// The choice of conditional content `c` with no else, as a build's.
    pub(super) fn shown_gate(&mut self, c: Comp) -> Option<GraphNode> {
        let Comp::Elem(t, e) = c else { return None };
        let Body::Choice(cid) = self.c.plans.templates[t.index()].row(e).body else {
            return None;
        };
        if !self.c.plans.choices[cid.index()].may_show_none() {
            return None;
        }
        let choice = self.component_type(c).choice_prop()?;
        Some(self.g.port(t, e, choice))
    }

    /// The sources of stand-in `w`: each port chooses among its members'
    /// port at its position (the missing value past a member's end) by
    /// `choice`, a conditional content's, or with none only reads them
    /// (a select built with every option). `none` is whether no case is
    /// shown, for a list whose length a value gives, in a conditional with
    /// no else: the list is then one blank (CHOICES-1.5).
    pub(super) fn stand_in_sources(
        &mut self,
        w: u32,
        choice: Option<GraphNode>,
        none: Option<GraphNode>,
    ) {
        let by = |none| IndexBy {
            index_label: &[],
            label: &[],
            none,
            case: true,
        };
        self.stand_in_sources_by(w, choice.map(|c| (c, none.map(by))));
    }

    /// [`Self::stand_in_sources`], or by an index from a value (`by`).
    fn stand_in_sources_by(&mut self, w: u32, choice: Option<(GraphNode, Option<IndexBy<'_>>)>) {
        let MadeKind::StandIn { members } = self.g.made[w as usize].kind.clone() else {
            unreachable!("a stand-in")
        };
        let t = self.g.made[w as usize].template;
        let ty = self.g.made[w as usize].component_type;
        let symbolic = members.iter().any(|&m| self.is_symbolic(m));
        let expr = ty.prop_index("expr");
        // What says how many entries a list has: its length, and what hides
        // each but the first.
        let n_public = self.g.made[w as usize].n_public;
        let hides: Vec<usize> = (self.shape(Comp::Made(w)).hide_slots(n_public))
            .skip(1)
            .collect();
        // Where its rows were dragged, kept by none of them.
        let no_anchors = (ty.prop_index("rowAnchors"))
            .filter(|_| members.iter().all(|&m| self.keeps_no_anchors(m)));
        for port in 0..n_public {
            if Some(port) == no_anchors {
                let (s, missing) = (self.slot(Comp::Made(w), port), self.missing());
                self.set(s, Def::Alias(missing));
                continue;
            }
            let branch: Vec<GraphNode> = members
                .iter()
                .map(|&m| {
                    // A symbolic stand-in's expression, from a member whose
                    // value is a number (a lowered math, or a number): that
                    // number as an expression, so a math leaf reading it
                    // has the number, or its text as written.
                    if symbolic && Some(port) == expr && !self.is_symbolic(m) {
                        let mt = self.component_type(m);
                        return match mt
                            .default_prop()
                            .and_then(|dp| mt.prop_index(dp))
                            .filter(|&q| q < self.n_public(m) && self.has_port(m, q))
                        {
                            Some(q) => {
                                let value = self.slot(m, q);
                                if let Some(form) = self.lowered_form(value, t, &[]) {
                                    return form;
                                }
                                self.op(
                                    t,
                                    crate::components::values::math::chosen_as_math(Some(mt)),
                                    vec![value],
                                )
                            }
                            None => self.missing(),
                        };
                    }
                    match self.member_cell(Comp::Made(w), m, port) {
                        // A member still being placed, with no ports yet:
                        // what the stand-in is made for reads it, a loop
                        // (`<math extend="$s"/>` in an option of `s`).
                        SameCell::At(q) if !self.has_port(m, q) => {
                            self.fail(Error::Cycle(self.comp_label(m)));
                            self.missing()
                        }
                        SameCell::At(q) => self.slot(m, q),
                        SameCell::PastHidden => self.constant(1.0),
                        SameCell::Is(v) => self.constant(v as f64),
                        SameCell::Past => self.missing(),
                    }
                })
                .collect();
            let first = branch[0];
            // One kind of value in every branch, which the stand-in holds:
            // a text, or a math held as an expression (a math list's
            // entries), else it is read as a number ("0, 1" for "1, 2").
            // One past the shorter list's end is the missing value.
            let holds = |k: PortType| branch.iter().any(|&b| self.value_type(b) == k);
            let kind = if holds(PortType::Text) {
                PortType::Text
            } else if holds(PortType::Math) {
                PortType::Math
            } else {
                self.value_type(first)
            };
            let def = match choice {
                None => {
                    let s = self.slot(Comp::Made(w), port);
                    self.g.select_reads.insert(s, branch.clone());
                    self.reading(&branch, t)
                }
                // By an index from a value: in chunks where it chooses among
                // more than one choose reads, and what it names nothing by.
                Some((index, Some(ref by)))
                    if !by.case || ty.entry_count_prop() == Some(port) || hides.contains(&port) =>
                {
                    let chosen =
                        self.choose_over(index, by.index_label, &branch, by.label, false, t);
                    Def::Alias(if ty.entry_count_prop() == Some(port) {
                        let one = self.constant(1.0);
                        let which = self.op(t, OpSpec::Add, vec![by.none, one]);
                        self.choose_over(which, &[], &[chosen, one], &[], false, t)
                    } else if hides.contains(&port) {
                        let hidden = self.op(t, OpSpec::Truthy, vec![chosen]);
                        self.op(t, OpSpec::Max, vec![hidden, by.none])
                    } else {
                        chosen
                    })
                }
                Some((choice, _)) => {
                    let n = byte(members.len());
                    let inputs = std::iter::once(choice).chain(branch).collect();
                    Def::op(GraphOp::Spec(OpSpec::Vec(VecOp::Choose { n })), inputs)
                }
            };
            if matches!(kind, PortType::Text | PortType::Math) {
                self.g
                    .typed
                    .push((self.slot(Comp::Made(w), port), kind.value_type()));
            }
            let s = self.slot(Comp::Made(w), port);
            self.set(s, def);
        }
        let ty = self.g.made[w as usize].component_type;
        if members.iter().any(|&m| self.is_symbolic(m))
            && let Some(pi) = ty.prop_index("expr")
        {
            let s = self.slot(Comp::Made(w), pi);
            self.g.typed.push((s, PortType::Math.value_type()));
        }
    }

    /// The stand-ins of choices whose branches hold copies of a list, made
    /// before a copy had its referent's length, as long as those are, as the
    /// build has them (`<case><list extend="$l"/></case>`, #4273). Before
    /// anything names one, as one that grows has other nodes.
    fn size_choice_lists(&mut self) {
        let mut stand_ins: Vec<_> = self.iface.iter().map(|(&k, &w)| (k, w)).collect();
        stand_ins.order();
        for (_, w) in stand_ins {
            let MadeKind::StandIn { members } = self.g.made[w as usize].kind.clone() else {
                continue;
            };
            let ty = self.g.made[w as usize].component_type;
            let mut copies = false;
            for &m in &members {
                if let Comp::Elem(t, e) = m
                    && self.component_type(m) == ty
                {
                    let tpl = &self.c.plans.templates[t.index()];
                    if tpl.plan(e).list == ListLen::AsReferent {
                        self.context = tpl.row(e).node;
                        copies |= self.place_list_copy(t, e, &mut Vec::new());
                    }
                }
            }
            if !copies || members.iter().any(|&m| self.component_type(m) != ty) {
                continue;
            }
            let n = members.iter().map(|&m| self.n_public(m)).max().unwrap_or(0);
            let made = &self.g.made[w as usize];
            if n > made.n_public {
                let (t, base) = (made.template, GraphNode::from_index(self.g.nodes.len()));
                for port in 0..n {
                    let port = port as u32;
                    self.node(t, NodeKind::Made { made: w, port });
                }
                let made = &mut self.g.made[w as usize];
                let (old, len) = (made.base, made.n_public);
                (made.base, made.n_public) = (base, n);
                // What it had is read by nothing.
                for port in 0..len {
                    self.set(old.offset(port), Def::Alias(base.offset(port)));
                }
            }
            if let Some(&first) = members.first() {
                self.copy_shape(Comp::Made(w), first);
            }
        }
    }

    /// Everything after stamping, in resolve's order.
    fn resolve_all(&mut self) {
        self.size_choice_lists();
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            self.context = self.c.plans.templates[t.index()].row(e).node;
            self.place_list_copy(t, e, &mut Vec::new());
        }
        self.expand_rows();
        let pending = std::mem::take(&mut self.pending);
        // A `$ref` child naming a copy that waits for the collects waits
        // with it.
        let mut waiting_refs = Vec::new();
        for &(t, id, _) in pending.iter().filter(|p| !p.2) {
            if self.waits_for_collects(t, id) {
                waiting_refs.push((t, id));
            } else {
                self.place(t, id);
            }
        }
        for &(t, id, _) in pending.iter().filter(|p| p.2) {
            if let Some(&m) = self.ref_children.get(&(t, id)) {
                self.indexed.insert(m, (t, id));
            }
        }
        self.gathering = true;
        for i in 0..self.collects.len() {
            let (t, e) = self.collects[i];
            self.expand_collect_once(t, e);
        }
        self.gathering = false;
        self.collects_done = true;
        for (t, e) in std::mem::take(&mut self.waiting) {
            self.context = self.c.plans.templates[t.index()].row(e).node;
            self.place_list_copy(t, e, &mut Vec::new());
        }
        for (t, id) in waiting_refs {
            self.place(t, id);
        }
        self.gathered_row_givers();
        for i in 0..self.point_lists.len() {
            let (t, e) = self.point_lists[i];
            self.expand_point_list_once(t, e);
        }
        for (m, list, t) in std::mem::take(&mut self.point_copies) {
            let copies = self.children(list).into_iter();
            let copies = copies.map(|orig| self.copy_of(orig, t)).collect();
            self.g.made[m as usize].children = copies;
        }
        for &(t, id, _) in pending.iter().filter(|p| p.2) {
            let m = self.ref_children.get(&(t, id)).copied();
            if m.is_none_or(|m| self.indexed.remove(&m).is_some()) {
                self.place(t, id);
            }
        }
        self.choice_sources();
        for i in 0..self.instances.len() {
            let (t, e) = self.instances[i];
            self.context = self.c.plans.templates[t.index()].row(e).node;
            self.sources(t, e);
        }
        self.aggregates();
        self.holds();
        self.view_reads_givers();
        self.view_reads_style_overrides();
    }

    /// The sources of the stand-ins of every choice: a conditional
    /// content's choose by its choice.
    fn choice_sources(&mut self) {
        let mut stand_ins: Vec<_> = self.iface.iter().map(|(&k, &w)| (k, w)).collect();
        stand_ins.order();
        for ((cid, _), w) in stand_ins {
            let def = &self.c.plans.choices[cid.index()];
            let (t, e) = def.at;
            let choice = self
                .component_type(Comp::Elem(t, e))
                .choice_prop()
                .filter(|_| def.reactive)
                .map(|pi| self.g.port(t, e, pi));
            let counted = self.g.made[w as usize].component_type.entry_count_prop();
            let whole = matches!(&self.g.made[w as usize].kind, MadeKind::StandIn { members }
                if members.iter().any(|&m| matches!(m, Comp::Elem(b, x)
                    if self.c.dast.is_whole_case_list(
                        self.c.plans.templates[b.index()].row(x).node))));
            let blank = counted.is_some() && def.may_show_none() && !whole;
            let none = choice.filter(|_| blank).map(|c| {
                let zero = self.constant(0.0);
                self.op(t, OpSpec::Eq, vec![c, zero])
            });
            self.stand_in_sources(w, choice, none);
        }
        self.stand_ins_done = true;
        self.index_stand_in_sources();
    }

    /// The sources of the stand-ins made since the last call for whichever
    /// item an index from a value names.
    pub(super) fn index_stand_in_sources(&mut self) {
        for (w, index, index_label, label) in std::mem::take(&mut self.index_stand_ins) {
            let MadeKind::StandIn { members } = &self.g.made[w as usize].kind else {
                unreachable!("a stand-in")
            };
            let n = members.len();
            let t = self.g.made[w as usize].template;
            let ones = vec![self.constant(1.0); n];
            let one = self.choose_over(index, &index_label, &ones, &[], false, t);
            let some = self.op(t, OpSpec::IsFinite, vec![one]);
            let none = self.op(t, OpSpec::Not, vec![some]);
            let by = IndexBy {
                index_label: &index_label,
                label: &label,
                none,
                case: false,
            };
            self.stand_in_sources_by(w, Some((index, Some(by))));
        }
    }

    /// The sources of every port of element `e` of template `t`; none for
    /// a copy of a list type that took its referent's, and none yet for an
    /// aggregate, which is wired once the tree is (`aggregates`).
    fn sources(&mut self, t: TemplateId, e: ElemId) {
        let c = self.c;
        let plan = c.plans.templates[t.index()].plan(e);
        // What it is a copy of, checked as every build checks it.
        if let Some(p) = plan.extend
            && let Some((referent, _)) = self.extend_referent(p, t, e)
        {
            self.extends.insert((t, e), referent);
        }
        if let Some(&n) = self.g.list_copies.get(&(t, e)) {
            // The settings of its own, as the build keeps them.
            let ty = c.plans.templates[t.index()].row(e).component_type;
            for pi in crate::compile::ir::own_settings(ty, plan) {
                if pi < n {
                    let from = self.g.port(t, e, pi);
                    let def = self.source(t, e, pi, from, &plan.props[pi]);
                    self.origin = None;
                    self.set(from, def);
                }
            }
            return;
        }
        self.share_math = !c.plans.expr_class.is_empty() && plan.hold.is_off();
        for (pi, src) in plan.props.iter().enumerate() {
            let from = self.g.port(t, e, pi);
            // What the cell holds is the port's type (ADR 0032).
            let port_type = self.port_type(t, e, pi);
            if port_type != PortType::Num {
                self.g.typed.push((from, port_type.value_type()));
            }
            let def = match src {
                Source::Flow(Flow::Aggregate(_)) => continue,
                // The first iteration's source, and the rest's as a later
                // one, made first.
                Source::Specialize(_, first, rest) => {
                    let rest = self.source(t, e, pi, from, rest);
                    self.origin = None;
                    self.g.later.push((from, rest));
                    self.source(t, e, pi, from, first)
                }
                src => self.source(t, e, pi, from, src),
            };
            if let Some(origin) = self.origin.take() {
                self.g.math.insert(from, origin);
            }
            if matches!(def, Def::Const(_) | Def::Given(_)) && src.gives_document_constant() {
                self.g.document.push(from);
            }
            self.set(from, def);
        }
    }

    /// The definition `src` gives port `pi` of element `e` of template `t`,
    /// node `from`.
    fn source(
        &mut self,
        t: TemplateId,
        e: ElemId,
        pi: usize,
        from: GraphNode,
        src: &'c Source,
    ) -> Def {
        match src {
            Source::Specialize(..) => unreachable!("a nested specialization"),
            Source::Leaf(leaf) => match leaf {
                Leaf::Given(v, _) => Def::Given(Known::of(*v)),
                Leaf::GivenText(id) => {
                    Def::Given(Known::of(crate::compile::ir::given_text_value(*id)))
                }
                // A handle, the engine's.
                Leaf::GivenMath(tree) => {
                    self.origin = tree.as_deref().cloned().map(MathOrigin::Tree);
                    Def::Given(tree.is_none().then_some(f64::NAN).into())
                }
                Leaf::Const(v) => Def::Const(Known::of(*v)),
                Leaf::ConstText(id) => Def::Const(Known::of(id.to_value())),
                Leaf::Scope(ScopeConst::IterIndex) => {
                    self.g.scope_leaves.insert(from, ScopeLeaf::IterIndex(t));
                    Def::Const(Known::of(self.position(t) as f64))
                }
                // What a seed decides, of which the graph holds no value.
                Leaf::Scope(ScopeConst::Draw) => {
                    self.g.scope_leaves.insert(from, ScopeLeaf::Draw);
                    Def::Const(Known::NONE)
                }
                // One stamped box stands for every entry: it reads both.
                Leaf::Scope(ScopeConst::SeedEntry(p, q)) => {
                    let matrix = self.one_cell(*p, t, e, pi).0;
                    let fallback = self.one_cell(*q, t, e, pi).0;
                    self.g.seeds.push((from, matrix));
                    self.g.seeds.push((from, fallback));
                    Def::Given(Known::of(f64::NAN))
                }
                // A copy with state's seed (ADR 0056): read when built,
                // never by a tick.
                Leaf::Scope(ScopeConst::SeedOf(arg) | ScopeConst::SeedOr(arg, _)) => {
                    let (target, _) = self.arg_node(t, e, pi, *arg);
                    self.g.seeds.push((from, target));
                    if let Leaf::Scope(ScopeConst::SeedOr(_, own)) = leaf {
                        let (own, _) = self.arg_node(t, e, pi, Arg::Own(*own));
                        self.g.seeds.push((from, own));
                    }
                    self.g.copied_seeds.insert(from);
                    Def::Given(Known::of(f64::NAN))
                }
            },
            Source::Flow(flow) => match flow {
                Flow::Alias(arg) => Def::Alias(self.arg(t, e, pi, from, *arg)),
                // An evaluate of one reference reads the number the cell
                // is, as the build wires it: the cell itself where it
                // holds a number.
                // A coordinate read from a value, as the build wires it.
                Flow::Op(spec, args)
                    if matches!(**spec, OpSpec::Sym(SymKind::Coordinate))
                        && let [Arg::Ref(read, _), Arg::Ref(..)] = **args =>
                {
                    let expr = self.arg(t, e, pi, from, args[0]);
                    let number = self.arg(t, e, pi, from, args[1]);
                    if self.value_type(expr) == PortType::Math {
                        Def::op(GraphOp::Spec(**spec), vec![expr])
                    } else if self.value_type(expr) == PortType::Text {
                        // The math the text writes, parsed in the tick.
                        let parse = self.c.plans.parse_of_text(read);
                        let math = self.op(t, parse, vec![expr]);
                        Def::op(GraphOp::Spec(**spec), vec![math])
                    } else {
                        Def::Alias(number)
                    }
                }
                Flow::Op(spec, args)
                    if matches!(**spec, OpSpec::Sym(SymKind::Evaluate))
                        && matches!(**args, [Arg::Ref(..)]) =>
                {
                    let input = self.arg(t, e, pi, from, args[0]);
                    if self.value_type(input) == PortType::Math {
                        Def::op(GraphOp::Spec(**spec), vec![input])
                    } else {
                        Def::Alias(input)
                    }
                }
                Flow::Op(spec, args) => {
                    let mut inputs = Vec::with_capacity(args.len());
                    for &a in args {
                        let input = self.arg(t, e, pi, from, a);
                        // A reference read by an operator is a number: text
                        // compares only through the planned `Eq` of own ports.
                        if let Arg::Ref(p, _) = a
                            && self.value_type(input) == PortType::Text
                            && !matches!(**spec, OpSpec::Sym(kind) if kind.reads_text())
                        {
                            self.fail(Error::Unsupported(format!(
                                "a text value (${}) used as a number",
                                self.c.ref_display(p)
                            )));
                        }
                        inputs.push(input);
                    }
                    if spec.joins_truths() {
                        self.g.author_ops.push(from);
                    }
                    Def::op(GraphOp::Spec(**spec), inputs)
                }
                Flow::VecOut(head, k) => Def::VecOut(self.g.port(t, e, head.index()), *k),
                Flow::Math(written) => {
                    let id = self.instantiate(*written, t);
                    if let Expr::Num(v) = *self.x.get(id) {
                        // Its own cell: lowering gives a shared constant.
                        Def::Const(Known::of(v))
                    } else if self.x.is_numeric(id) {
                        let number = self.lower(id, t);
                        if self.is_math_coord(*written, id) {
                            // Its number, or its math, as a build wires it.
                            let math = self.coord_math(*written, t);
                            Def::op(GraphOp::Spec(OpSpec::NumberOrMath), vec![number, math])
                        } else {
                            Def::Alias(number)
                        }
                    } else if self.c.plans.coord_maths.contains(written) {
                        // Math with a symbol of its own, `2$m+c`.
                        Def::Alias(self.coord_math(*written, t))
                    } else {
                        Def::Const(Known::of(f64::NAN))
                    }
                }
                // The author's value, as a build gives it.
                Flow::Symbol(_) => Def::Given(Known::NONE),
                Flow::MathHandle(id, post) => {
                    if self.port_type(t, e, pi) == PortType::Math {
                        // Math text with nothing to read is the author's
                        // value, state when a student can write it (ADR
                        // 0018), as `<math>5</math>` is.
                        match self.sym_source(*id, *post, t) {
                            Def::Const(k) if k.get().is_none() => Def::Given(Known::NONE),
                            def => def,
                        }
                    } else if let Some(vp) = self.lowered_value(t, e, pi, *id) {
                        // A numeric math is not a math cell (ADR 0005),
                        // but shows its expression while its value is
                        // missing (ADR 0046).
                        let value = self.g.port(t, e, vp);
                        self.blank_source(*id, *post, t, Some(value))
                    } else {
                        Def::Const(Known::of(f64::NAN))
                    }
                }
                Flow::MathValue(id) => {
                    if self.is_symbolic(Comp::Elem(t, e)) {
                        // A `<math>`'s value stands for its `expr`.
                        let at = self
                            .component_type(Comp::Elem(t, e))
                            .expr_of(pi)
                            .expect("a math's value stands for its expr")
                            .at;
                        let expr = self.g.port(t, e, usize::from(at));
                        Def::op(GraphOp::Spec(OpSpec::Sym(SymKind::Evaluate)), vec![expr])
                    } else {
                        let id = self.instantiate(*id, t);
                        if let Expr::Num(v) = *self.x.get(id) {
                            Def::Given(Known::of(v))
                        } else {
                            Def::Alias(self.lower(id, t))
                        }
                    }
                }
                Flow::SymExpr(id, post) => self.sym_source(*id, *post, t),
                // A lowered math's text as written, which it shows (#3471),
                // as a build makes it; a symbolic one shows its `expr`.
                Flow::MathWritten(id, post) => {
                    if !self.is_symbolic(Comp::Elem(t, e))
                        && crate::components::values::math::shows_written(
                            self.component_type(Comp::Elem(t, e)),
                            self.c.plans,
                            *id,
                        )
                    {
                        self.blank_source(*id, *post, t, None)
                    } else if !self.is_symbolic(Comp::Elem(t, e))
                        && let Some(form) = self.referent_form(*id, *post, t)
                    {
                        Def::Alias(match *post {
                            Post::None => form,
                            post => {
                                self.op(t, OpSpec::Sym(SymKind::Normalize { post }), vec![form])
                            }
                        })
                    } else {
                        Def::Const(Known::of(f64::NAN))
                    }
                }
                Flow::WrittenEntry(id) => match self.sym_source(*id, Post::None, t) {
                    Def::Const(k) if k.get().is_none() => Def::Given(Known::NONE),
                    def => def,
                },
                // A tuple's entry: as the build places it.
                Flow::MathEntry(id) => {
                    if self.port_type(t, e, pi) == PortType::Math {
                        // An entry of math text alone is the author's
                        // value too, as a math's is (ADR 0018).
                        match self.sym_source(*id, Post::None, t) {
                            Def::Const(k) if k.get().is_none() => Def::Given(Known::NONE),
                            def => def,
                        }
                    } else {
                        let id = self.instantiate(*id, t);
                        if self.x.is_numeric(id) {
                            Def::Alias(self.lower(id, t))
                        } else {
                            Def::Const(Known::of(f64::NAN))
                        }
                    }
                }
                Flow::ValueOf(expr, numeric) => {
                    if self.port_type(t, e, expr.index()) == PortType::Math {
                        let expr = self.g.port(t, e, expr.index());
                        Def::op(GraphOp::Spec(OpSpec::Sym(SymKind::Evaluate)), vec![expr])
                    } else if self.port_type(t, e, numeric.index()) == PortType::Text {
                        // As the build: the number a text writes.
                        let text = self.g.port(t, e, numeric.index());
                        let op = SymKind::TextAsNumber {
                            nan: false,
                            latex: false,
                        };
                        Def::op(GraphOp::Spec(OpSpec::Sym(op)), vec![text])
                    } else {
                        Def::Alias(self.g.port(t, e, numeric.index()))
                    }
                }
                Flow::HeldOf(expr, numeric) => {
                    let held = if self.port_type(t, e, expr.index()) == PortType::Math {
                        expr
                    } else {
                        numeric
                    };
                    Def::Alias(self.g.port(t, e, held.index()))
                }
                Flow::HeldBy(by, math, numeric) => {
                    let held = if self.port_type(t, e, by.index()) == PortType::Math {
                        math
                    } else {
                        numeric
                    };
                    Def::Alias(self.g.port(t, e, held.index()))
                }
                Flow::Aggregate(_) => unreachable!("an aggregate is wired from the tree"),
            },
        }
    }

    /// The node argument `arg` of element `e` of template `t` names, read
    /// as node `from`: a reference's read keeps its label; the missing
    /// value for a reference with no referent.
    fn arg(&mut self, t: TemplateId, e: ElemId, pi: usize, from: GraphNode, arg: Arg) -> GraphNode {
        let (target, label) = self.arg_node(t, e, pi, arg);
        if let Some(label) = label {
            self.label(from, target, &label);
        }
        target
    }

    /// The node argument `arg` of port `pi` of element `e` names, and the
    /// label of a read of it through a reference.
    fn arg_node(
        &mut self,
        t: TemplateId,
        e: ElemId,
        pi: usize,
        arg: Arg,
    ) -> (GraphNode, Option<Label>) {
        let (target, label) = match arg {
            Arg::Own(port) => return (self.g.port(t, e, port.index()), None),
            Arg::Elem(x, port) => return (self.g.port(t, x, port.index()), None),
            Arg::Const(k) => return (self.constant(k), None),
            Arg::Ref(p, Sel::Whole) => {
                let (node, label) = self.one_cell(p, t, e, pi);
                (Some(node), label)
            }
            Arg::Ref(p, Sel::Coord(j)) => {
                // A point's coordinates, or a tuple's entries.
                let (nodes, label) = self.resolve_ref(p, t, Some(2));
                // One math whose tuple is known only as the document runs
                // (a math input, an entry an input chooses): its entry
                // `j + 1`, the blank past its entries (#3444).
                // A text is the math it writes, parsed in the tick, as a
                // `<point>` reads it (CORE-REQUESTS row 152), as the build
                // reads it.
                let one = match *nodes.as_slice() {
                    [Some(node)] if self.value_type(node) == PortType::Text => {
                        let parsed = self.op(t, OpSpec::Sym(SymKind::TextAsMath), vec![node]);
                        self.label(parsed, node, &label);
                        Some(parsed)
                    }
                    [Some(node)] => self.math_target(node),
                    _ => None,
                };
                if let Some(expr) = one {
                    let k = self.constant(f64::from(j) + 1.0);
                    let point = (self.c.plans.templates[t.index()].row(e).component_type)
                        .is_made_of_points();
                    let s = self.op(t, OpSpec::Sym(SymKind::CoordEntry { point }), vec![expr, k]);
                    self.label(s, expr, &label);
                    // Its number, or the symbol that shows it, as the build
                    // reads it.
                    return (self.op(t, OpSpec::Sym(SymKind::Coordinate), vec![s]), None);
                }
                // The one coordinate of a point of one dimension (`$Q.xs`,
                // #2989) is its first, as the build reads it.
                let lone = nodes.len() == 1 && j == 0;
                // A reference naming nothing at the load (an entry of an
                // empty list): each coordinate the blank, as the build
                // reads it (#3444).
                let missing = self.missing();
                if nodes.is_empty() || nodes[..] == [None] || nodes[..] == [Some(missing)] {
                    return (missing, None);
                }
                // The fourth of a point of three is the blank, and the third
                // of one of two, as the build reads them (#4315, #4287).
                if j >= 2 && nodes.len() >= 2 && nodes.len() <= j as usize {
                    return (missing, None);
                }
                if !lone && (nodes.len() < 2 || nodes.len() <= j as usize) {
                    let component_type = self.c.plans.templates[t.index()].row(e).component_type;
                    self.fail(Error::ArityMismatch {
                        component_type: component_type.tag().into(),
                        prop: "coords".into(),
                        expected: 2,
                        got: nodes.len(),
                    });
                }
                let node = nodes.get(j as usize).copied().flatten();
                // An entry that is math, as the build reads it.
                if let Some(entry) = node
                    && self.value_type(entry) == PortType::Math
                {
                    let number = self.op(t, OpSpec::Sym(SymKind::Coordinate), vec![entry]);
                    self.label(number, entry, &label);
                    return (number, None);
                }
                (node, label)
            }
            Arg::Ref(p, Sel::Dims) => {
                let (nodes, label) = self.resolve_ref(p, t, Some(2));
                // One math whose tuple is known only as the document runs:
                // its count.
                if let &[Some(node)] = nodes.as_slice()
                    && let Some(expr) = self.math_target(node)
                {
                    return (
                        self.op(t, OpSpec::Sym(SymKind::CoordCount), vec![expr]),
                        None,
                    );
                }
                let n = self.constant(nodes.len() as f64);
                (Some(n), label)
            }
            Arg::Ref(p, Sel::Joined) => {
                let (nodes, label) = self.resolve_ref(p, t, None);
                if nodes.is_empty() || nodes.len() > usize::from(u8::MAX) {
                    // Entries the link can't count (a math's from an
                    // input): refused, not a blank.
                    self.fail(Error::Unsupported(JOINED_UNCOUNTED.into()));
                    (None, label)
                } else {
                    let nodes: Vec<GraphNode> =
                        nodes.into_iter().map(|n| self.or_missing(n)).collect();
                    let join = OpSpec::Sym(SymKind::Join {
                        n: crate::limits::byte(nodes.len()),
                        kinds: 0,
                        booleans: false,
                        writes: false,
                    });
                    (Some(self.op(t, join, nodes)), label)
                }
            }
            Arg::Ref(p, Sel::Item(i, j)) => {
                let (items, label) = self.resolve_items(p, t);
                let node = items.get(i as usize).and_then(|item| item[j as usize]);
                (node, label)
            }
            Arg::Ref(p, Sel::Port(k)) => {
                // A referent without the port (one of another type, which
                // its extend has failed for) gives the missing value.
                self.over_items_one(t, &|this| {
                    let (at, _, label) = this.resolve(p, t);
                    let node = match at {
                        walk::At::Missing => None,
                        at => this
                            .extended_component(at, p, t, &label)
                            .filter(|&c| this.has_port(c, k as usize))
                            .map(|c| this.slot(c, k as usize)),
                    };
                    (node, label)
                })
            }
        };
        let target = self.or_missing(target);
        (target, Some(label))
    }

    /// `node`, which port `pi` of element `e` of template `t` reads with
    /// `label`; or, where the port is the expression of a copy that may be
    /// of one, and `node` that of a math that is a number: that number as an
    /// expression, as the build has it (`Expander::as_expr`).
    pub(super) fn as_expr(
        &mut self,
        node: GraphNode,
        (t, e): (TemplateId, ElemId),
        pi: usize,
        label: &Label,
    ) -> GraphNode {
        let reader = Comp::Elem(t, e);
        let expr = |this: &Self, c: Comp| this.component_type(c).prop_index("expr");
        let Some((of, at)) = self.comp_of(node) else {
            return node;
        };
        if expr(self, reader) != Some(pi)
            || !self.is_symbolic(reader)
            || expr(self, of) != Some(at)
            || self.is_symbolic(of)
        {
            return node;
        }
        let ty = self.component_type(of);
        let Some(value) = ty.default_prop().and_then(|dp| ty.prop_index(dp)) else {
            return node;
        };
        let value = self.slot(of, value);
        let spec = OpSpec::Sym(SymKind::NumberAsMath {
            writes: true,
            symbolic: true,
        });
        let math = self.op(t, spec, vec![value]);
        self.label(math, value, label);
        math
    }

    /// The one node plan `p` names from template `t`, read by port `pi` of
    /// element `e`, and the label of a read of it; a reference naming
    /// another number of cells fails as the build's arity check does.
    fn one_cell(&mut self, p: RefId, t: TemplateId, e: ElemId, pi: usize) -> (GraphNode, Label) {
        let (nodes, label) = self.resolve_ref(p, t, Some(1));
        // An entry naming nothing at the load (of an empty list): the
        // blank, as the build reads it (CORE-REQUESTS row 174).
        if nodes.is_empty() && !self.c.plans.refs[p.index()].entries.is_empty() {
            return (self.missing(), label);
        }
        if nodes.len() != 1 {
            let component_type = self.c.plans.templates[t.index()].row(e).component_type;
            let props = &self.c.plans.templates[t.index()].plan(e).props;
            let prop = port_name(component_type, props, pi);
            self.fail(Error::ArityMismatch {
                component_type: component_type.tag().into(),
                prop: prop.into(),
                expected: 1,
                got: nodes.len(),
            });
        }
        let node = nodes.first().copied().flatten();
        (self.or_missing(node), label)
    }

    /// Place made component `m` now, where it is a `$ref` child still to
    /// be placed whose turn may come before what it waits on is: one
    /// with no index, waiting for no collect.
    fn place_early(&mut self, m: u32) {
        let Some(at) = self.pending.iter().position(|&(t, id, has_index)| {
            !has_index && self.ref_children.get(&(t, id)) == Some(&m)
        }) else {
            return;
        };
        let (t, id, _) = self.pending[at];
        if self.waits_for_collects(t, id) {
            return;
        }
        self.pending.remove(at);
        let context = self.context;
        self.place(t, id);
        self.context = context;
    }

    /// The references written on a loop from element `e` of template `t`
    /// back to it, through its `extend` plan `p` naming a conditional whose
    /// cases hold a bare reference to it, or to another conditional whose
    /// cases do (`<math name="c" extend="$Y"/>`, `$X` in a case of `Y`, `$c`
    /// in a case of `X`): their macro nodes and the element's own, in
    /// document order. Decided from the source, whichever case shows.
    fn extend_loop(&self, p: RefId, t: TemplateId, e: ElemId) -> Option<Vec<NodeId>> {
        let tpls = &self.c.plans.templates;
        let target = |q: RefId, from: TemplateId| -> Option<(TemplateId, ElemId)> {
            let plan = &self.c.plans.refs[q.index()];
            if plan.prop.is_some()
                || !plan.entries.is_empty()
                || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            {
                return None;
            }
            let Some(&Step::Elem(x)) = plan.steps.last() else {
                return None;
            };
            let mut rt = from;
            for _ in 0..plan.hops {
                rt = tpls[rt.index()].parent?.0;
            }
            Some((rt, x))
        };
        let choice_at = |(ct, ce): (TemplateId, ElemId)| match tpls[ct.index()].row(ce).body {
            Body::Choice(cid) => Some(cid),
            _ => None,
        };
        let mut seen = Vec::new();
        let mut todo = vec![(target(p, t)?, Vec::new())];
        while let Some((at, marks)) = todo.pop() {
            if seen.contains(&at) || seen.len() > 64 {
                continue;
            }
            seen.push(at);
            let Some(cid) = choice_at(at) else {
                continue;
            };
            for &bt in &self.c.plans.choices[cid.index()].branches {
                let tpl = &tpls[bt.index()];
                // What the case holds, inside the `<case>` too.
                let mut held: Vec<Child> = tpl.children.clone();
                let mut k = 0;
                while k < held.len() {
                    if let Child::Elem(x) = held[k]
                        && matches!(tpl.row(x).body, Body::Plain)
                        && tpl.row(x).component_type.plays(Role::Case)
                    {
                        held.extend(tpl.row(x).children.iter().cloned());
                    }
                    k += 1;
                }
                for child in &held {
                    // A `$ref` child, or what outlining made of one (`$X`
                    // of a conditional, a conditional extending it).
                    let (q, node) = match *child {
                        Child::Macro(id) => match tpl.tables.ref_child_plans[id.index()] {
                            RefChildPlan::Ref(q) => (q, tpl.ref_children[id.index()].node),
                            _ => continue,
                        },
                        Child::Elem(x) => match tpl.row(x).extend {
                            Some(q) if tpl.row(x).node != NodeId::NONE => (q, tpl.row(x).node),
                            _ => continue,
                        },
                        Child::Text(_) => continue,
                    };
                    let Some(to) = target(q, bt) else { continue };
                    let mut on = marks.clone();
                    on.push(node);
                    if to == (t, e) {
                        // The extend itself is a reference on the loop.
                        on.push(tpls[t.index()].row(e).node);
                        on.retain(|&n| n != NodeId::NONE);
                        on.order();
                        return Some(on);
                    }
                    todo.push((to, on));
                }
            }
        }
        None
    }

    /// The component an `extend` plan `p` of element `e` of template `t`
    /// names, of the element's own type: None for an index past the count,
    /// and for what fails, as the build's check of it fails.
    pub(super) fn extend_referent(
        &mut self,
        p: RefId,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(Comp, Label)> {
        let (at, _, label) = self.resolve(p, t);
        if matches!(at, walk::At::Missing) {
            return None;
        }
        let referent = self.extended_component(at, p, t, &label)?;
        // An iteration holding one `$ref` (`<repeat>$m</repeat>`): that
        // component, placed now if its turn is still to come, so it has
        // the type it names, not the root's that stands in (#3811).
        if let Comp::Made(m) = referent {
            self.place_early(m);
        }
        let (rk, own) = (
            self.component_type(referent),
            self.c.plans.templates[t.index()].row(e).component_type,
        );
        // A list over a value made from its tag's list holds its entries
        // (a copy of a list of points with pieces of its own, #4971).
        if !rk.same_tag_as(own) && rk.over_value() != Some(own) {
            // What a copied container holds is boxed at the container.
            if self.context.is_none()
                && let Some(n) = cycles::written_around(self.c, &self.g, Comp::Elem(t, e))
            {
                self.context = n;
            }
            // One whose referent's cases name, through conditionals, the
            // element itself is that loop, an error at each reference on
            // it (DIAGNOSTICS-2.5, #5013): the type it is of follows it.
            if let Some(marks) = self.extend_loop(p, t, e) {
                let own = self.c.plans.templates[t.index()].row(e).node;
                let boxes = marks.iter().copied().filter(|&n| n != own).collect();
                self.fail(Error::CycleAt {
                    label: self.comp_label(Comp::Elem(t, e)),
                    marks,
                    boxes,
                });
                return None;
            }
            self.fail(Error::ExtendTypeMismatch {
                referent: self.c.ref_written(p),
                referent_type: rk.tag().into(),
                component_type: own.tag().into(),
            });
            return None;
        }
        Some((referent, label))
    }

    // ---- components ---------------------------------------------------------

    /// The type of component `c`.
    /// The component made component `m` belongs to without being its
    /// child: a stand-in's choice.
    pub(super) fn made_owner(&self, m: u32) -> Option<Comp> {
        self.g.made[m as usize].owner
    }

    pub(super) fn component_type(&self, c: Comp) -> ComponentType {
        match c {
            Comp::Elem(t, e) => self.c.plans.templates[t.index()].row(e).component_type,
            Comp::Made(m) => self.g.made[m as usize].component_type,
        }
    }

    /// Whether component `c` is an element that writes attribute `name`.
    pub(super) fn writes(&self, c: Comp, name: &str) -> bool {
        let Comp::Elem(t, e) = c else { return false };
        let node = self.c.plans.templates[t.index()].row(e).node;
        !node.is_none() && self.c.dast.attr_peek(node, name).is_some()
    }

    /// The layout of component `c`'s list: its type's, with the entries
    /// it decides, or its referent's when it copies one (ADR 0053).
    pub(super) fn shape(&self, c: Comp) -> ListShape {
        let own = self.g.own_entries.get(&c).copied().or_else(|| match c {
            Comp::Elem(t, e) => self.c.plans.templates[t.index()].plan(e).list.own_entry(),
            Comp::Made(_) => None,
        });
        ListShape::new(self.component_type(c), own)
    }

    /// Copy `referent`'s own entries, if it decides them, to `c`, which
    /// takes its ports. A stand-in of one value (of a selection of one)
    /// has no entries to be of a kind.
    pub(super) fn copy_shape(&mut self, c: Comp, referent: Comp) {
        if let Some(own) = self.shape(referent).own
            && crate::components::ListShape::decides(self.component_type(c))
        {
            self.g.own_entries.insert(c, own);
        }
    }

    /// The plan of point or vector `c` that counts its coordinates: its
    /// own, or for a copy of one (a collect's item, #4850) the plan of the
    /// one it copies, whose `numDimensions` its own aliases. As the build
    /// finds it (`Builder::coords_plan_props`).
    pub(super) fn coords_plan_props(&self, c: Comp) -> Option<&[Source]> {
        let ty = self.component_type(c);
        let Some(crate::components::TextKind::Coords(n, ..)) = ty.text_kind() else {
            return crate::aggregate::AggregateTree::plan_props(self, c);
        };
        let mut c = c;
        for _ in 0..crate::limits::MAX_POINT_DIMS * 8 {
            if let Comp::Elem(..) = c {
                return crate::aggregate::AggregateTree::plan_props(self, c);
            }
            let Def::Alias(to) = self.g.defs[self.slot(c, n).index()] else {
                return None;
            };
            match self.comp_of(to) {
                Some((k, pi)) if pi == n && self.component_type(k) == ty => c = k,
                _ => return None,
            }
        }
        None
    }

    /// How many public ports component `c` has.
    pub(super) fn n_public(&self, c: Comp) -> usize {
        match c {
            Comp::Elem(t, e) => {
                if let Some(&n) = self.g.list_copies.get(&(t, e)) {
                    return n;
                }
                let tpl = &self.c.plans.templates[t.index()];
                let ty = tpl.row(e).component_type;
                tpl.plan(e)
                    .n_public(ty)
                    .unwrap_or_else(|| ty.prop_defs().len())
            }
            Comp::Made(m) => self.g.made[m as usize].n_public,
        }
    }

    /// Whether component `c` has port `port`, public or not.
    pub(super) fn has_port(&self, c: Comp, port: usize) -> bool {
        match c {
            Comp::Elem(t, e) => port < self.g.n_ports[t.index()][e.index()] as usize,
            Comp::Made(m) => port < self.g.made[m as usize].n_public,
        }
    }

    /// The node of port `port` of component `c`.
    pub(super) fn slot(&self, c: Comp, port: usize) -> GraphNode {
        match c {
            Comp::Elem(t, e) => self.g.port(t, e, port),
            Comp::Made(m) => {
                debug_assert!(port < self.g.made[m as usize].n_public);
                self.g.made[m as usize].base.offset(port)
            }
        }
    }

    /// The template component `c` is stamped in.
    pub(super) fn template_of(&self, c: Comp) -> TemplateId {
        match c {
            Comp::Elem(t, _) => t,
            Comp::Made(m) => self.g.made[m as usize].template,
        }
    }

    /// The component and port of node `n`, when it is a component's.
    pub(super) fn comp_of(&self, n: GraphNode) -> Option<(Comp, usize)> {
        let node = self.g.nodes[n.index()];
        match node.kind {
            NodeKind::Port { elem, port } => Some((Comp::Elem(node.template, elem), port as usize)),
            NodeKind::Made { made, port } => Some((Comp::Made(made), port as usize)),
            NodeKind::Read => None,
        }
    }

    /// The children of component `c` as the stamping made them,
    /// at this point of the stamping: an iteration's, every option's, a
    /// conditional content's cases, a case's branch, a collect's copies or
    /// a point list's points once expanded, or an element's own.
    pub(super) fn children(&self, c: Comp) -> Vec<Comp> {
        let Comp::Elem(t, e) = c else {
            let Comp::Made(m) = c else { unreachable!() };
            if let Some(of) = self.g.made[m as usize].gathers_of {
                return self.children(of);
            }
            return self.g.made[m as usize].children.clone();
        };
        let row = self.c.plans.templates[t.index()].row(e);
        match &row.body {
            Body::Repeat { template } => self.root_children(*template),
            Body::Choice(cid) => {
                let def = &self.c.plans.choices[cid.index()];
                if def.reactive {
                    self.cases[&(t, e)].iter().map(|&m| Comp::Made(m)).collect()
                } else {
                    def.branches
                        .iter()
                        .flat_map(|&b| self.root_children(b))
                        .collect()
                }
            }
            Body::Collect { .. } => self.elem_children.get(&(t, e)).cloned().unwrap_or_default(),
            _ if row.component_type.holds_list_points() => {
                self.elem_children.get(&(t, e)).cloned().unwrap_or_default()
            }
            // A list's rows, once made.
            Body::Plain => match self.elem_children.get(&(t, e)) {
                Some(rows) => rows.clone(),
                // An element written where it reads a value (ADR 0113) is
                // never among the children it draws.
                None => {
                    let tpl = &self.c.plans.templates[t.index()];
                    let drawn: Vec<Child> = row
                        .children
                        .iter()
                        .filter(|k| !matches!(**k, Child::Elem(x) if tpl.row(x).is_value()))
                        .cloned()
                        .collect();
                    self.child_comps(t, &drawn)
                }
            },
        }
    }

    /// Template `t`'s own children: an iteration's, an option's, a case's.
    pub(super) fn root_children(&self, t: TemplateId) -> Vec<Comp> {
        self.child_comps(t, &self.c.plans.templates[t.index()].children)
    }

    /// The components template `t` holds as a wrapper: its children, but
    /// those not counted (LISTS-2.4).
    pub(super) fn wrapped(&self, t: TemplateId) -> Vec<Comp> {
        let tpl = &self.c.plans.templates[t.index()];
        let mut counted = tpl.children.clone();
        counted.retain(|c| !self.c.plans.uncounted(t, c));
        self.child_comps(t, &counted)
    }

    /// Whether the wrapper `c`, a case of it for a conditional, holds text,
    /// which its component's value alone would leave out (`2<math>x</math>`).
    fn holds_text_beside(&self, c: Comp) -> bool {
        let plans = &self.c.plans;
        let Comp::Elem(t, e) = c else { return false };
        let row = plans.templates[t.index()].row(e);
        let text = |held: &[Child]| {
            held.iter().any(
                |k| matches!(k, Child::Text(s) if !self.c.dast.strings.get(*s).trim().is_empty()),
            )
        };
        match row.body {
            Body::Choice(cid) => {
                (plans.choices[cid.index()].branches.iter()).any(|&b| self.c.text_beside_shown(b))
            }
            _ => text(&row.children),
        }
    }

    /// Component `c`'s children but those not counted among a wrapper's
    /// components (LISTS-2.4).
    pub(super) fn shown_children(&self, c: Comp) -> Vec<Comp> {
        if let Comp::Elem(t, e) = c {
            let tpl = &self.c.plans.templates[t.index()];
            let row = tpl.row(e);
            match row.body {
                Body::Repeat { template } => return self.wrapped(template),
                Body::Plain
                    if !row.component_type.holds_list_points()
                        && !self.elem_children.contains_key(&(t, e)) =>
                {
                    let mut counted = row.children.clone();
                    counted.retain(|k| {
                        !matches!(k, Child::Elem(x) if tpl.row(*x).is_value())
                            && !self.c.plans.uncounted(t, k)
                    });
                    return self.child_comps(t, &counted);
                }
                _ => {}
            }
        }
        let mut all = self.children(c);
        all.retain(|&k| !self.component_type(k).is_aside());
        // A select of several options picks as many, of one option too, and
        // one with an option that holds nothing may pick that.
        if let (&[one], Comp::Elem(t, e)) = (&all[..], c)
            && let Body::Choice(cid) = self.c.plans.templates[t.index()].row(e).body
            && let def = &self.c.plans.choices[cid.index()]
            && !def.reactive
            && (def.num_to_select.is_none_or(|n| n > 1)
                || (def.branches.iter()).any(|&b| self.wrapped(b).is_empty()))
        {
            all.push(one);
        }
        all
    }

    fn child_comps(&self, t: TemplateId, children: &[Child]) -> Vec<Comp> {
        children
            .iter()
            .filter_map(|ch| match ch {
                Child::Elem(x) => Some(Comp::Elem(t, *x)),
                Child::Macro(id) => Some(Comp::Made(self.ref_children[&(t, *id)])),
                Child::Text(_) => None,
            })
            .collect()
    }

    /// The type of port `pi` of element `e` of template `t`, as the type
    /// pass settled it.
    pub(super) fn port_type(&self, t: TemplateId, e: ElemId, pi: usize) -> PortType {
        let off = self.c.plans.templates[t.index()].sealed.elems[e.index()].slot_off;
        self.c.plans.port_type(t.index(), off.offset(pi))
    }

    /// What node `n` holds: an element port's type, or past the ports its
    /// element reserves what it aliases; a stand-in's what its members
    /// hold at its position, a text or a math when one does; a made
    /// alias's what it aliases.
    pub(super) fn value_type(&self, n: GraphNode) -> PortType {
        self.value_type_within(n, 32)
    }

    fn value_type_within(&self, n: GraphNode, depth: u32) -> PortType {
        if depth == 0 {
            return PortType::Num;
        }
        let alias = |s: &Self| match &s.g.defs[n.index()] {
            Def::Alias(one) => s.value_type_within(*one, depth - 1),
            // What a made component computes: a number made a math (a row
            // of a list of maths), a gathered entry's text.
            Def::Op(op) => match **op {
                GraphOp::Spec(OpSpec::Shown | OpSpec::ReadOnly) => op
                    .inputs()
                    .first()
                    .map_or(PortType::Num, |&a| s.value_type_within(a, depth - 1)),
                GraphOp::Spec(OpSpec::Sym(kind)) if kind.makes_text() => PortType::Text,
                GraphOp::Spec(OpSpec::Sym(kind)) if kind.makes_math() => PortType::Math,
                _ => PortType::Num,
            },
            _ => PortType::Num,
        };
        match self.comp_of(n) {
            Some((Comp::Elem(t, e), pi)) => {
                let tpl = &self.c.plans.templates[t.index()];
                let reserved = tpl
                    .plan(e)
                    .props
                    .len()
                    .max(tpl.row(e).component_type.prop_defs().len());
                if pi < reserved {
                    self.port_type(t, e, pi)
                } else {
                    // A copy of a list type's point past the ports its
                    // element reserves: what it aliases.
                    alias(self)
                }
            }
            Some((Comp::Made(m), pi)) => match &self.g.made[m as usize].kind {
                MadeKind::StandIn { members } => {
                    let mut kind = PortType::Num;
                    for &member in members {
                        if let SameCell::At(q) = self.member_cell(Comp::Made(m), member, pi) {
                            let held = match member {
                                // One in a branch nothing reads has no
                                // nodes: the type it is planned with.
                                Comp::Elem(t, e) if !self.has_port(member, q) => {
                                    let plan = self.c.plans.templates[t.index()].plan(e);
                                    match q < plan.props.len() {
                                        true => self.port_type(t, e, q),
                                        false => PortType::Num,
                                    }
                                }
                                _ => self.value_type_within(self.slot(member, q), depth - 1),
                            };
                            match held {
                                PortType::Num => {}
                                k => kind = k,
                            }
                        }
                    }
                    kind
                }
                MadeKind::Alias => alias(self),
                MadeKind::Case => PortType::Num,
            },
            // A choose holds what its branches hold (ADR 0041); an entry
            // inside a math handle is math.
            None => match &self.g.defs[n.index()] {
                Def::Op(op) => match **op {
                    GraphOp::Spec(OpSpec::Sym(
                        SymKind::Entry
                        | SymKind::EntryInside { .. }
                        | SymKind::ListItem
                        | SymKind::CoordEntry { .. }
                        // A math's `vector` is math, as the build has it
                        // (#3444).
                        | SymKind::EntriesVector
                        | SymKind::NumberAsMath { .. }
                        | SymKind::NumberAsWritten { .. },
                    )) => PortType::Math,
                    // A math's text or LaTeX (#4417).
                    GraphOp::Spec(OpSpec::Sym(SymKind::MathText { .. })) => PortType::Text,
                    GraphOp::Spec(OpSpec::Vec(
                        VecOp::Choose { .. } | VecOp::ChooseY { .. } | VecOp::Follow,
                    )) => {
                        let mut kind = PortType::Num;
                        for &input in &op.inputs()[1..] {
                            match self.value_type_within(input, depth - 1) {
                                PortType::Num => {}
                                k => kind = k,
                            }
                        }
                        kind
                    }
                    _ => PortType::Num,
                },
                _ => PortType::Num,
            },
        }
    }

    /// The cell of stand-in `w`'s member `member` that is `w`'s port `pi`:
    /// a list's entry at the same place, wherever the two lists' lengths
    /// put it, as the build has it; of a member of another type, the prop
    /// of the same name ([`ComponentType::stand_in_prop`]).
    fn member_cell(&self, w: Comp, member: Comp, pi: usize) -> SameCell {
        (self.shape(w)).cell_in(
            self.n_public(w),
            pi,
            self.shape(member),
            self.n_public(member),
        )
    }

    /// Whether component `c`'s `expr` is a math cell.
    pub(super) fn is_symbolic(&self, c: Comp) -> bool {
        match self.component_type(c).prop_index("expr") {
            // One still being placed (a loop through a select) has no
            // ports to read yet, whatever its type has.
            Some(pi) if pi < self.n_public(c) && self.has_port(c, pi) => {
                self.value_type(self.slot(c, pi)) == PortType::Math
            }
            _ => false,
        }
    }

    /// When node `n` is a prop that stands for an expression (a symbolic
    /// math's `expr` or `value`, a function, a math answer's props), the
    /// node of that expression: where its type says ([`ExprOf`](crate::components::ExprOf)), when
    /// the port it names is math.
    pub(super) fn math_target(&self, n: GraphNode) -> Option<GraphNode> {
        self.expr_target(n)
            // A math cell that stands for no prop's expression (an entry
            // of a math list, ADR 0041) is its own.
            .or_else(|| (self.value_type(n) == PortType::Math).then_some(n))
    }

    /// The expression node a prop stands for, by its type's
    /// [`ExprOf`](crate::components::ExprOf).
    pub(super) fn expr_target(&self, n: GraphNode) -> Option<GraphNode> {
        // What a cell chooses among symbolic maths (`$r[$k].m`).
        if let Some(&expr) = self.chosen_exprs.get(&n) {
            return Some(expr);
        }
        let (c, pi) = self.comp_of(n)?;
        let crate::components::ExprOf { at, when } = self.component_type(c).expr_of(pi)?;
        let when = usize::from(when);
        (when < self.n_public(c) && self.value_type(self.slot(c, when)) == PortType::Math)
            .then(|| self.slot(c, usize::from(at)))
    }

    /// The slots of prop `sel` of component `c`, None for one that is
    /// missing (a point past the list's end); None as a whole for a derived
    /// prop, which names no slots.
    pub(super) fn sel_slots(&self, c: Comp, sel: PropSel) -> Option<Vec<Option<GraphNode>>> {
        let at = match sel {
            PropSel::Parts { .. } => {
                let used = self
                    .component_type(c)
                    .parts_used(sel, self.coords_plan_props(c));
                return Some(
                    sel.parts()[..used]
                        .iter()
                        .map(|&i| Some(self.slot(c, i as usize)))
                        .collect(),
                );
            }
            // A table's points whole (a segment's `endpoints`), each one's
            // coordinates in turn.
            PropSel::TableList => {
                return Some(
                    (self.component_type(c).table_point_positions().iter())
                        .flatten()
                        .map(|&i| Some(self.slot(c, i as usize)))
                        .collect(),
                );
            }
            // Made where the reference is resolved (ADR 0127).
            PropSel::Derived { .. } => return None,
            PropSel::At(at) => at,
        };
        let n = self.n_public(c);
        let shape = self.shape(c);
        let coord = |k: usize, j: usize| shape.list_slot(n, k, j).map(|i| self.slot(c, i));
        let w = shape.width();
        Some(match at {
            PropAt::Position(i) => vec![Some(self.slot(c, i))],
            PropAt::Item(k) => (0..w).map(|j| coord(k, j)).collect(),
            PropAt::Coord(k, j) => vec![coord(k, j)],
            PropAt::List => (1..=shape.list_len(n))
                .flat_map(|k| (0..w).map(move |j| (k, j)))
                .map(|(k, j)| coord(k, j))
                .collect(),
            PropAt::Sequence(s) => shape
                .sequence_slots(n, s)
                .map(|i| Some(self.slot(c, i)))
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_coords() {
        let ip = |terms: Vec<IndexTerm>| IndexPlan { terms };
        // `$r[$i-2]` inside r: depth 1 referencing, entering depth 1.
        assert_eq!(
            index_coord(&ip(vec![IndexTerm::Iter(0), IndexTerm::Const(-2)]), 1, 1),
            Coord::Keep(-2)
        );
        // `$r[2]` from the document.
        assert_eq!(
            index_coord(&ip(vec![IndexTerm::Const(2)]), 0, 1),
            Coord::Reset
        );
        // An outer index used on an inner repeat.
        assert_eq!(
            index_coord(&ip(vec![IndexTerm::Iter(1)]), 2, 2),
            Coord::Reset
        );
    }
}
