//! Requests whose inverse cannot land. A binary operator writes one input and
//! holds the others at their current values. When an essential cell the
//! request would write also reaches the requested cell along another path
//! (`S − b·S·I`), the held inputs move with the write and the request misses.
//! Such a request is refused.
//!
//! A cell's *written* cells are the essential cells its inverse can reach,
//! through each operator to the inputs it may write ([`Graph::writes`]). Paths
//! are counted from each written cell forward through every input of every
//! node, saturating at 2. A vector operator counts as one node: its outputs
//! take the largest count of its inputs, not their sum.
//!
//! The analysis reads a graph through [`Graph`], which asks three things: what
//! computes a cell and reads which inputs, which inputs an operator's inverse
//! may write, and whether a constant flag holds a cell. The program answers
//! them for the tick ([`ProgramGraph`]), and the template graph's
//! definitions for the compile's warnings (`compile/graph/refuse.rs`), so a
//! document refuses the
//! requests the load warned of, from one rule (ADR 0015, ADR 0035).

use crate::order::InOrder as _;
use std::rc::Rc;

use super::{Entries, Instr, InstrIdx, Op, Program, SymEntry, VecOp};
use crate::index::CellIdx;
use crate::index::Idx;

/// What `analyze` found for one asked cell.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Finding<C> {
    /// The inverse would write `source`, which reaches the cell along more
    /// than one path: the request is refused.
    Twice { source: C },
    /// The inverse writes no cell, and no flag holds the cell: what
    /// computes it has no way back (a `<sort>`'s values), `drops` when an
    /// operator on the way drops every request. An action's target that
    /// is this can never take a write.
    Unwritable { drops: bool },
    /// The inverse writes no cell at all: everything the request reaches is
    /// held by a constant flag (`fixed`) or has no inverse (#3178), so no
    /// request on the cell ever lands.
    Nowhere,
}

/// What a node computes with: one input written by its inverse, as a
/// scalar operator; several outputs moved together, as a vector one; or a
/// symbolic operator, which has no scalar inverse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NodeKind {
    Scalar,
    Vector,
    Symbolic,
}

/// A graph of cells and the nodes that compute them, as the analysis reads
/// one. Cells and nodes are positions: below `n_cells` and `n_nodes`.
pub(crate) trait Graph {
    type Cell: Idx;
    type Node: Idx;
    fn n_cells(&self) -> usize;
    fn n_nodes(&self) -> usize;
    /// The node computing `cell`; none for an essential cell or a constant.
    fn producer(&self, cell: Self::Cell) -> Option<Self::Node>;
    /// What `node` reads, in its operator's order.
    fn inputs(&self, node: Self::Node) -> impl Iterator<Item = Self::Cell> + '_;
    /// The cells `node` computes.
    fn outputs(&self, node: Self::Node) -> impl Iterator<Item = Self::Cell> + '_;
    /// The cells `node` computes, each with the input positions it reads
    /// as a mask ([`VecOp::output_reads`]): every input for a scalar or
    /// symbolic node.
    fn output_reads(&self, node: Self::Node) -> impl Iterator<Item = (Self::Cell, u64)> + '_;
    /// The input positions `node`'s inverse may write: bit `k` for input
    /// `k`.
    fn writes(&self, node: Self::Node) -> u64;
    fn kind(&self, node: Self::Node) -> NodeKind;
    /// Whether vector node `node` inverts from any of its outputs, or
    /// several together, to the same write (a point's constraint program,
    /// which writes the point asked, constrained; the places chosen, a list
    /// of as many written at once), or is a choice, whose place a condition
    /// gives: its outputs read together are one path to what it writes, and
    /// what it reads and doesn't write is none.
    fn joint(&self, node: Self::Node) -> bool;
    /// Whether symbolic node `node` inverts entry by entry, a value two
    /// entries write taking the first entry's (a tuple, `($a, 2$a)`,
    /// INTERACTION-2.4): each entry is a path of its own.
    fn first_wins(&self, node: Self::Node) -> bool;
    /// Whether symbolic node `node` is a list joined of its parts, written
    /// part by part: as [`Self::first_wins`], where each part writes one
    /// value (`$m $m`). A sort's item writes one of several, by the order.
    fn joins(&self, node: Self::Node) -> bool;
    /// Whether symbolic node `node` reads only its input's shape, the
    /// count of its entries (`numDimensions`, a gate on it, #2989): no
    /// entry an inverse writes changes it, so it is no path for a value.
    fn shape_only(&self, node: Self::Node) -> bool;
    /// Whether symbolic node `node` reads its inputs after the first only
    /// where the first is blank ([`super::SymKind::reads_fallback`]): one
    /// path, its first input's.
    fn first_only(&self, _node: Self::Node) -> bool {
        false
    }
    /// Whether symbolic node `node` is a sort's order, which says where each
    /// of its keys comes, not what a value is: the paths through it are the
    /// most through one key, as a choice between values takes them. One
    /// source several keys read (a repeat's `for`) is so written through the
    /// one entry a request is on, and the sort sorts again (LISTS-1.2, #5140).
    fn orders(&self, node: Self::Node) -> bool;
    /// What `node` does with the entries of a value.
    fn entries(&self, node: Self::Node) -> Entries;
    /// Of the inputs symbolic node `node` reads, those its inverse writes
    /// when the inputs a request can change are `lands`: a formula's one
    /// changeable value, reached through `+ − × ÷`, and each entry's of a
    /// tuple (INTERACTION-2.2). None for a node whose inverse writes all of
    /// [`Self::writes`] whatever they are.
    fn reach(
        &self,
        node: Self::Node,
        lands: &dyn Fn(Self::Cell) -> bool,
    ) -> Option<Vec<Self::Cell>>;
    fn is_essential(&self, cell: Self::Cell) -> bool;
    /// Whether a constant flag holds `cell`, so no request reaches it and
    /// its inverse writes nothing.
    fn held_always(&self, cell: Self::Cell) -> bool;
    /// Whether a flag that can change holds `cell` (`fixed="$b"`): while
    /// it does, a request on it lands nowhere (#5179).
    fn held_sometimes(&self, _cell: Self::Cell) -> bool {
        false
    }
}

/// Whether a request on `cell` may reach a cell a flag that can change
/// holds, along what the inverses write (#5179): a write that is refused
/// while a reader's value holds it. A cell a constant flag holds ends the
/// walk there: that is the refusal `analyze` finds.
pub(crate) fn may_be_held<G: Graph>(graph: &G, cell: G::Cell) -> bool {
    let mut seen = vec![false; graph.n_cells()];
    let mut stack = vec![cell];
    while let Some(c) = stack.pop() {
        if std::mem::replace(&mut seen[c.index()], true) {
            continue;
        }
        if graph.held_always(c) {
            continue;
        }
        if graph.held_sometimes(c) {
            return true;
        }
        if graph.is_essential(c) {
            continue;
        }
        let Some(node) = graph.producer(c) else {
            continue;
        };
        let mask = graph.writes(node);
        stack.extend(
            graph
                .inputs(node)
                .enumerate()
                .filter(|&(k, _)| crate::program::writes_input(mask, k))
                .map(|(_, b)| b),
        );
    }
    false
}

/// A program as a graph: its instructions over its cells.
pub(crate) struct ProgramGraph<'a> {
    instrs: &'a [Instr],
    operands: &'a [CellIdx],
    vecs: &'a [VecOp],
    syms: &'a [SymEntry],
    producer: &'a [InstrIdx],
    essentials: std::ops::Range<usize>,
    /// Per cell, whether a constant flag holds it.
    held_always: &'a [bool],
    /// Where the program's templates are.
    engine: &'a crate::sym::Engine,
}

impl<'a> ProgramGraph<'a> {
    /// A scheduled program's graph, with `held_always` one entry per cell.
    pub(crate) fn of(
        program: &'a Program,
        essentials: std::ops::Range<usize>,
        held_always: &'a [bool],
        engine: &'a crate::sym::Engine,
    ) -> Self {
        ProgramGraph {
            instrs: &program.instrs,
            operands: &program.operands,
            vecs: &program.vecs,
            syms: &program.syms,
            producer: &program.producer,
            essentials,
            held_always,
            engine,
        }
    }

    /// The template of `node`, a formula whose value is asked of its leaves.
    fn formula(&self, node: InstrIdx) -> Option<crate::sym::Handle> {
        match self.instrs[node.index()].op {
            Op::Sym(_, _, s, _) => match self.syms[s.index()].kind {
                super::SymKind::Instantiate { template, post } => post.solves().then_some(template),
                _ => None,
            },
            _ => None,
        }
    }
}

impl Graph for ProgramGraph<'_> {
    type Cell = CellIdx;
    type Node = InstrIdx;

    fn n_cells(&self) -> usize {
        self.held_always.len()
    }

    fn n_nodes(&self) -> usize {
        self.instrs.len()
    }

    fn producer(&self, cell: CellIdx) -> Option<InstrIdx> {
        let p = self.producer[cell.index()];
        (!p.is_none()).then_some(p)
    }

    fn inputs(&self, node: InstrIdx) -> impl Iterator<Item = CellIdx> + '_ {
        self.instrs[node.index()].op.inputs(self.operands)
    }

    fn outputs(&self, node: InstrIdx) -> impl Iterator<Item = CellIdx> + '_ {
        let ins = &self.instrs[node.index()];
        (0..ins.op.n_out()).map(move |k| ins.out.offset(k))
    }

    fn output_reads(&self, node: InstrIdx) -> impl Iterator<Item = (CellIdx, u64)> + '_ {
        let ins = &self.instrs[node.index()];
        let vec = match ins.op {
            Op::Vec(_, _, v, _) => Some(self.vecs[v.index()]),
            _ => None,
        };
        (0..ins.op.n_out()).map(move |k| {
            let mask = vec.map_or(u64::MAX, |v| v.output_reads(k));
            (ins.out.offset(k), mask)
        })
    }

    fn writes(&self, node: InstrIdx) -> u64 {
        self.instrs[node.index()].op.writes(self.vecs, self.syms)
    }

    fn kind(&self, node: InstrIdx) -> NodeKind {
        match self.instrs[node.index()].op {
            // A sequence's entry has no way back, as a scalar with none.
            Op::Vec(_, _, v, _) if matches!(self.vecs[v.index()], VecOp::SequenceEntry { .. }) => {
                NodeKind::Scalar
            }
            Op::Vec(..) => NodeKind::Vector,
            Op::Sym(..) => NodeKind::Symbolic,
            _ => NodeKind::Scalar,
        }
    }

    fn joint(&self, node: InstrIdx) -> bool {
        matches!(
            self.instrs[node.index()].op,
            Op::Vec(_, _, v, _) if matches!(self.vecs[v.index()], VecOp::Constrain { .. } | VecOp::ChosenPlaces { .. } | VecOp::Choose { .. })
        ) || matches!(
            self.instrs[node.index()].op,
            Op::Sym(_, _, s, _) if matches!(self.syms[s.index()].kind, super::SymKind::OnFunction { .. } | super::SymKind::TextsRanked { .. })
        )
    }

    fn reach(&self, node: InstrIdx, lands: &dyn Fn(CellIdx) -> bool) -> Option<Vec<CellIdx>> {
        let cells = self
            .engine
            .template_reach(self.formula(node)?, &|c| lands(CellIdx::new(c)));
        Some(cells.into_iter().map(CellIdx::new).collect())
    }

    fn first_wins(&self, node: InstrIdx) -> bool {
        self.formula(node)
            .is_some_and(|h| self.engine.template_has_entries(h))
            || matches!(
                self.instrs[node.index()].op,
                Op::Sym(_, _, s, _) if matches!(
                    self.syms[s.index()].kind,
                    super::SymKind::Tuple { .. }
                        | super::SymKind::ListOf { .. }
                        | super::SymKind::LiveList { .. }
                        | super::SymKind::MatrixFit { .. }
                        | super::SymKind::Bracketed { .. }
                        | super::SymKind::Join { writes: true, .. }
                )
            )
    }

    fn joins(&self, node: InstrIdx) -> bool {
        matches!(
            self.instrs[node.index()].op,
            Op::Sym(_, _, s, _) if matches!(self.syms[s.index()].kind, super::SymKind::ListJoin { writes: true, .. })
        )
    }

    fn shape_only(&self, node: InstrIdx) -> bool {
        matches!(
            self.instrs[node.index()].op,
            Op::Sym(_, _, s, _) if self.syms[s.index()].kind.shape_only()
        )
    }

    fn first_only(&self, node: InstrIdx) -> bool {
        match self.instrs[node.index()].op {
            Op::Sym(_, _, s, _) => {
                let kind = self.syms[s.index()].kind;
                // A point in space reads after its math how many
                // coordinates it has, which no write changes.
                kind.reads_fallback() || kind == super::SymKind::PointInSpace
            }
            // A coordinate's math shows it; its number is written.
            Op::NumberOrMath(..) => true,
            _ => false,
        }
    }

    fn orders(&self, node: InstrIdx) -> bool {
        matches!(
            self.instrs[node.index()].op,
            Op::Sym(_, _, s, _) if matches!(self.syms[s.index()].kind, super::SymKind::Order { .. })
        )
    }

    fn entries(&self, node: InstrIdx) -> Entries {
        match self.instrs[node.index()].op {
            Op::Sym(_, _, s, _) => self.syms[s.index()].kind.entries(),
            _ => Entries::None,
        }
    }

    fn is_essential(&self, cell: CellIdx) -> bool {
        self.essentials.contains(&cell.index())
    }

    fn held_always(&self, cell: CellIdx) -> bool {
        self.held_always[cell.index()]
    }
}

/// For each cell of `asked`, what its inverse runs into, if anything; in
/// the order of `asked`, at most one finding each (`Twice` first). A node
/// in a loop is never counted.
pub(crate) fn analyze<G: Graph>(graph: &G, asked: &[G::Cell]) -> Vec<(G::Cell, Finding<G::Cell>)> {
    let n_cells = graph.n_cells();
    let mut walker = Walker {
        graph,
        start: Vec::new(),
        readers: Vec::new(),
    };

    // What each asked cell's inverse writes, and the asked cells by what
    // they write.
    let mut memo = Memo {
        at: vec![u32::MAX; n_cells],
        walked: Vec::new(),
    };
    let mut buffers = (Vec::new(), Vec::new());
    // Per written cell, its group in `by_source`; u32::MAX for none.
    let mut group = vec![u32::MAX; n_cells];
    let mut by_source: Vec<(G::Cell, Vec<usize>)> = Vec::new();
    // Per asked cell, what its walk found, a bit each: DROPS, an operator
    // on the way drops every request; HELD, the cell itself is held;
    // UNWRITTEN, it is computed and its inverse writes nothing.
    const DROPS: u8 = 1;
    const HELD: u8 = 2;
    const UNWRITTEN: u8 = 4;
    let mut found = vec![0u8; asked.len()];
    for (a, &cell) in asked.iter().enumerate() {
        let walked = walker.walk(cell, &mut memo, &mut buffers);
        if walked.drops {
            found[a] |= DROPS;
        }
        // The cell itself held, through what it is bound to (an input
        // aliasing a `fixed` value): no request on it lands (#3178).
        // So is one whose inverse reaches only what is held (a choice
        // input bound to a `fixed` text, choiceInput.bind).
        if graph.held_always(cell) || (walked.held && walked.written.as_slice().is_empty()) {
            found[a] |= HELD;
        }
        // Computed (not a constant, as an action's unused slot), and its
        // inverse writes nothing.
        if graph.producer(cell).is_some() && !walked.held && walked.written.as_slice().is_empty() {
            found[a] |= UNWRITTEN;
        }
        for &e in walked.written.as_slice() {
            if group[e.index()] == u32::MAX {
                group[e.index()] = by_source.len() as u32;
                by_source.push((e, Vec::new()));
            }
            by_source[group[e.index()] as usize].1.push(a);
        }
    }
    // A group asking only the written cell itself reaches it once.
    by_source.retain(|(e, group)| group.iter().any(|&a| asked[a] != *e));
    let mut twice: Vec<Option<G::Cell>> = vec![None; asked.len()];
    if !by_source.is_empty() {
        count_groups(&mut walker, &memo, asked, &mut by_source, &mut twice);
    }
    asked
        .iter()
        .enumerate()
        .filter_map(|(a, &cell)| {
            let (drops, held, unwritten) = (
                found[a] & DROPS != 0,
                found[a] & HELD != 0,
                found[a] & UNWRITTEN != 0,
            );
            match (twice[a], drops) {
                (Some(e), _) => Some((cell, Finding::Twice { source: e })),
                (None, true) if unwritten => Some((cell, Finding::Unwritable { drops: true })),
                // What does run backward is written, and the rest stays
                // (a tuple's entries, INTERACTION-1.3): nothing to say.
                (None, true) => None,
                (None, false) if held => Some((cell, Finding::Nowhere)),
                (None, false) if unwritten => Some((cell, Finding::Unwritable { drops: false })),
                (None, false) => None,
            }
        })
        .collect()
}

/// For each group of asked cells by the cell they write, count the paths
/// from that cell, and record in `twice` the asked cells it reaches more
/// than once. A group whose region has no node where paths join is
/// reached once everywhere, and is not counted.
fn count_groups<G: Graph>(
    walker: &mut Walker<'_, G>,
    memo: &Memo<G::Cell>,
    asked: &[G::Cell],
    by_source: &mut [(G::Cell, Vec<usize>)],
    twice: &mut [Option<G::Cell>],
) {
    let (n_cells, n_nodes) = (walker.graph.n_cells(), walker.graph.n_nodes());
    // Paths from each written cell, into one scratch array.
    let mut scratch = Scratch {
        count: vec![[0; DEPTHS]; n_cells],
        touched: Vec::new(),
        seen: vec![false; n_nodes],
        seen_list: Vec::new(),
        waiting: vec![0; n_nodes],
        relevant: vec![false; n_cells],
        relevant_list: Vec::new(),
    };
    by_source.order_by_key(|&(e, _)| e.index());
    for (e, group) in by_source.iter() {
        if walker.mark_relevant(group.iter().map(|&a| asked[a]), &mut scratch) {
            if walker.readers.is_empty() {
                walker.index_readers();
            }
            walker.count_from(*e, memo, &mut scratch);
            for &a in group {
                if twice[a].is_none() && scratch.count[asked[a].index()][0] > 1 {
                    twice[a] = Some(*e);
                }
            }
        }
        scratch.reset();
    }
}

/// The essential cells an inverse can write from a cell, and whether it
/// meets an operator that drops every request on the way. Shared between
/// a cell and the one its inverse passes a request to.
#[derive(Debug, Clone)]
struct Walked<C> {
    written: Written<C>,
    drops: bool,
    /// Whether the walk stopped at a cell a constant flag holds.
    held: bool,
}

impl<C> Default for Walked<C> {
    fn default() -> Self {
        Walked {
            written: Written::None,
            drops: false,
            held: false,
        }
    }
}

/// The essential cells a walk writes: none or one inline, several shared.
#[derive(Debug, Clone)]
enum Written<C> {
    None,
    One(C),
    Many(Rc<[C]>),
}

impl<C> Written<C> {
    fn as_slice(&self) -> &[C] {
        match self {
            Written::None => &[],
            Written::One(e) => std::slice::from_ref(e),
            Written::Many(es) => es,
        }
    }
}

/// A walk's scratch: the cells to visit, each with whether its written
/// inputs are on the stack already, and the written inputs of one node.
type Buffers<C> = (Vec<(C, bool)>, Vec<C>);

/// Each cell's walk, once walked: `at` indexes `walked`, `u32::MAX` for a
/// cell not reached yet.
struct Memo<C> {
    at: Vec<u32>,
    walked: Vec<Walked<C>>,
}

impl<C> Memo<C> {
    fn get(&self, c: usize) -> Option<&Walked<C>> {
        self.walked.get(self.at[c] as usize)
    }

    fn set(&mut self, c: usize, w: Walked<C>) {
        match self.walked.get_mut(self.at[c] as usize) {
            Some(slot) => *slot = w,
            None => {
                self.at[c] = self.walked.len() as u32;
                self.walked.push(w);
            }
        }
    }
}

/// How deep an entry of an entry is told apart: a coordinate of one of a
/// shape's points, among its points, an item of a list. Deeper ones count
/// as the last.
const DEPTHS: usize = 5;

/// Path counts from one written cell, and what to clear after it.
struct Scratch<C, N> {
    /// Per cell, at `d` the paths of a request that changes one entry of
    /// one entry, `d` deep, of its value; at 0, of any request. Never more
    /// at a deeper one.
    count: Vec<[u8; DEPTHS]>,
    touched: Vec<C>,
    seen: Vec<bool>,
    seen_list: Vec<N>,
    /// Per downstream node, its inputs from downstream not yet counted.
    waiting: Vec<u32>,
    /// Cells from which an asked cell of the group can be reached: the
    /// only cells whose counts matter.
    relevant: Vec<bool>,
    relevant_list: Vec<C>,
}

impl<C: Idx, N: Idx> Scratch<C, N> {
    fn reset(&mut self) {
        for &c in &self.touched {
            self.count[c.index()] = [0; DEPTHS];
        }
        for &i in &self.seen_list {
            self.seen[i.index()] = false;
        }
        for &c in &self.relevant_list {
            self.relevant[c.index()] = false;
        }
        self.touched.clear();
        self.seen_list.clear();
        self.relevant_list.clear();
    }
}

/// The graph with the nodes reading each cell, compressed: those of cell
/// `c` are `readers[start[c]..start[c + 1]]`, made only for a count.
struct Walker<'a, G: Graph> {
    graph: &'a G,
    start: Vec<u32>,
    readers: Vec<G::Node>,
}

impl<G: Graph> Walker<'_, G> {
    /// Make `start` and `readers`.
    fn index_readers(&mut self) {
        let (n_cells, n_nodes) = (self.graph.n_cells(), self.graph.n_nodes());
        let nodes = || (0..n_nodes).map(G::Node::from_index);
        let mut start = vec![0u32; n_cells + 1];
        for node in nodes() {
            for c in self.graph.inputs(node) {
                start[c.index() + 1] += 1;
            }
        }
        for c in 0..n_cells {
            start[c + 1] += start[c];
        }
        let mut fill = start.clone();
        let mut readers = vec![G::Node::from_index(0); start[n_cells] as usize];
        for node in nodes() {
            for c in self.graph.inputs(node) {
                readers[fill[c.index()] as usize] = node;
                fill[c.index()] += 1;
            }
        }
        self.start = start;
        self.readers = readers;
    }

    /// The nodes reading `cell`.
    fn readers(&self, cell: G::Cell) -> &[G::Node] {
        let (s, t) = (self.start[cell.index()], self.start[cell.index() + 1]);
        &self.readers[s as usize..t as usize]
    }

    /// The inputs of `node` its inverse may write, into `out`.
    fn written_inputs(&self, node: G::Node, out: &mut Vec<G::Cell>) {
        out.clear();
        let mask = self.graph.writes(node);
        out.extend(
            self.graph
                .inputs(node)
                .enumerate()
                .filter(|&(k, _)| crate::program::writes_input(mask, k))
                .map(|(_, c)| c),
        );
    }

    /// What an inverse from `cell` can write, memoized by cell.
    fn walk(
        &self,
        cell: G::Cell,
        memo: &mut Memo<G::Cell>,
        (stack, below): &mut Buffers<G::Cell>,
    ) -> Walked<G::Cell> {
        if let Some(w) = memo.get(cell.index()) {
            return w.clone();
        }
        stack.clear();
        stack.push((cell, false));
        while let Some((c, expanded)) = stack.pop() {
            let i = c.index();
            if memo.get(i).is_some() && !expanded {
                continue;
            }
            if self.graph.held_always(c) {
                memo.set(
                    i,
                    Walked {
                        held: true,
                        ..Walked::default()
                    },
                );
                continue;
            }
            if self.graph.is_essential(c) {
                memo.set(
                    i,
                    Walked {
                        written: Written::One(c),
                        drops: false,
                        held: false,
                    },
                );
                continue;
            }
            let Some(node) = self.graph.producer(c) else {
                memo.set(i, Walked::default());
                continue;
            };
            self.written_inputs(node, below);
            if !expanded {
                // Mark it open: a loop back to it writes nothing.
                memo.set(i, Walked::default());
                stack.push((c, true));
                for &b in below.iter() {
                    if memo.get(b.index()).is_none() {
                        stack.push((b, false));
                    }
                }
                continue;
            }
            // A formula's inverse writes the leaves it can be solved for: with
            // several changeable ones, or one in a power, none, and every
            // request is dropped (INTERACTION-2.2).
            let lands = |b: &G::Cell| {
                memo.get(b.index())
                    .is_some_and(|w| !w.written.as_slice().is_empty())
            };
            if below.iter().any(lands)
                && let Some(reach) = self.graph.reach(node, &|b| lands(&b))
            {
                if reach.is_empty() {
                    memo.set(
                        i,
                        Walked {
                            drops: true,
                            ..Walked::default()
                        },
                    );
                    continue;
                }
                below.retain(|b| reach.contains(b));
            }
            let own_drops = below.is_empty()
                && self.graph.kind(node) == NodeKind::Scalar
                && self.graph.inputs(node).next().is_some();
            let walked = match below.as_slice() {
                // One written input, as every scalar operator: share it.
                [b] => {
                    let sub = memo.get(b.index()).cloned().unwrap_or_default();
                    Walked {
                        written: sub.written,
                        drops: sub.drops || own_drops,
                        held: sub.held,
                    }
                }
                _ => {
                    let mut written: Vec<G::Cell> = Vec::new();
                    let mut drops = own_drops;
                    let mut held = false;
                    for b in below.iter() {
                        if let Some(sub) = memo.get(b.index()) {
                            drops |= sub.drops;
                            held |= sub.held;
                            for &e in sub.written.as_slice() {
                                if !written.contains(&e) {
                                    written.push(e);
                                }
                            }
                        }
                    }
                    Walked {
                        written: match written[..] {
                            [] => Written::None,
                            [e] => Written::One(e),
                            _ => Written::Many(written.into()),
                        },
                        drops,
                        held,
                    }
                }
            };
            memo.set(i, walked);
        }
        memo.get(cell.index()).cloned().unwrap_or_default()
    }

    /// Mark the cells from which one of `targets` can be reached, through
    /// every input of every node: the region a count needs. Whether paths
    /// can join in it: whether it has a node that sums the counts of two
    /// inputs or more (not a vector operator, which takes their largest).
    fn mark_relevant(
        &self,
        targets: impl Iterator<Item = G::Cell>,
        scratch: &mut Scratch<G::Cell, G::Node>,
    ) -> bool {
        let mut joins = false;
        let mut todo: Vec<G::Cell> = Vec::new();
        for c in targets {
            if !scratch.relevant[c.index()] {
                scratch.relevant[c.index()] = true;
                scratch.relevant_list.push(c);
                todo.push(c);
            }
        }
        while let Some(c) = todo.pop() {
            let Some(node) = self.graph.producer(c) else {
                continue;
            };
            let mut n = 0;
            for input in self.graph.inputs(node) {
                n += 1;
                if !scratch.relevant[input.index()] {
                    scratch.relevant[input.index()] = true;
                    scratch.relevant_list.push(input);
                    todo.push(input);
                }
            }
            joins |= n > 1 && self.graph.kind(node) != NodeKind::Vector;
        }
        joins
    }

    /// How many paths lead from cell `e` to each cell downstream of it,
    /// saturating at 2, into `scratch`: a scalar or symbolic node sums its
    /// inputs' counts, a vector one takes their largest.
    fn count_from(
        &self,
        e: G::Cell,
        memo: &Memo<G::Cell>,
        scratch: &mut Scratch<G::Cell, G::Node>,
    ) {
        let graph = self.graph;
        scratch.count[e.index()] = [1; DEPTHS];
        scratch.touched.push(e);
        // The nodes downstream of `e`, then in schedule order.
        let mut todo = vec![e];
        while let Some(c) = todo.pop() {
            for &node in self.readers(c) {
                let matters = graph.outputs(node).any(|o| scratch.relevant[o.index()]);
                if matters && !scratch.seen[node.index()] {
                    scratch.seen[node.index()] = true;
                    scratch.seen_list.push(node);
                    todo.extend(graph.outputs(node));
                }
            }
        }
        // Count in an order where each node follows those of its inputs
        // downstream of `e`: Kahn's, over the downstream alone.
        let downstream = std::mem::take(&mut scratch.seen_list);
        let mut ready = Vec::new();
        for &node in &downstream {
            let waiting = graph
                .inputs(node)
                .filter(|&c| {
                    graph
                        .producer(c)
                        .is_some_and(|p| p != node && scratch.seen[p.index()])
                })
                .count() as u32;
            scratch.waiting[node.index()] = waiting;
            if waiting == 0 {
                ready.push(node);
            }
        }
        while let Some(node) = ready.pop() {
            let counts: Vec<u32> = graph
                .inputs(node)
                .map(|c| scratch.count[c.index()][0] as u32)
                .collect();
            let vector = graph.kind(node) == NodeKind::Vector;
            // Distinct outputs of one joint vector node (a point's
            // constrained `x` and `y`, read by its tuple, #4241) invert
            // together to one write: one path, the largest of their counts.
            // The same output read twice is two.
            let mut sum = 0u32;
            let mut joint: Vec<(G::Node, Vec<G::Cell>, u32)> = Vec::new();
            // An entry-by-entry node's entries are written each on its own,
            // the first write to a value winning (INTERACTION-2.4): the most
            // paths through one entry that writes `e`.
            let first_wins = graph.first_wins(node)
                || graph.joins(node)
                    && graph.inputs(node).all(|c| {
                        memo.get(c.index())
                            .is_none_or(|w| w.written.as_slice().len() < 2)
                    });
            let writes_e = |c: G::Cell| {
                memo.get(c.index())
                    .is_none_or(|w| w.written.as_slice().contains(&e))
            };
            let shape_only = graph.shape_only(node);
            let first_only = graph.first_only(node);
            let orders = graph.orders(node);
            for (i, (c, &k)) in graph.inputs(node).zip(&counts).enumerate() {
                if shape_only || (first_only && i > 0) {
                    continue;
                }
                if orders {
                    sum = sum.max(k);
                    continue;
                }
                if first_wins {
                    if writes_e(c) {
                        sum = sum.max(k);
                    }
                    continue;
                }
                let producer = graph.producer(c).filter(|&p| p != node && graph.joint(p));
                match producer {
                    None => sum += k,
                    Some(p) => match joint.iter_mut().find(|(q, _, _)| *q == p) {
                        None => joint.push((p, vec![c], k)),
                        Some((_, read, most)) if !read.contains(&c) => {
                            read.push(c);
                            *most = (*most).max(k);
                        }
                        Some(_) => sum += k,
                    },
                }
            }
            let sum = sum + joint.iter().map(|&(_, _, k)| k).sum::<u32>();
            // The count for a request that changes one entry, deeper and
            // deeper (ADR 0026, amended): an entry taken of a value made of
            // its entries is that entry's, the largest here.
            let at = |c: G::Cell, d: usize| scratch.count[c.index()][d.min(DEPTHS - 1)] as u32;
            let mut by_depth = [0u32; DEPTHS];
            by_depth.fill(sum);
            let entries = graph.entries(node);
            for (d, by) in by_depth.iter_mut().enumerate() {
                let mut inputs = graph.inputs(node);
                match entries {
                    Entries::None => {}
                    Entries::Makes { from, .. } if d > 0 => {
                        let other: u32 = inputs.by_ref().take(from).map(|c| at(c, 0)).sum();
                        *by = other + inputs.map(|c| at(c, d - 1)).max().unwrap_or(0);
                    }
                    Entries::Makes { .. } => {}
                    Entries::Keeps => {
                        *by = inputs.next().map_or(0, |c| at(c, d));
                    }
                    Entries::Takes { item } => {
                        let Some(of) = inputs.next() else { continue };
                        // An item of a value that isn't made as a list is
                        // the value, whole.
                        let mut made = graph.producer(of);
                        while let Some(p) = made
                            && graph.entries(p) == Entries::Keeps
                        {
                            made = graph.inputs(p).next().and_then(|c| graph.producer(c));
                        }
                        let of_list = made.is_some_and(|p| {
                            matches!(graph.entries(p), Entries::Makes { list: true, .. })
                        });
                        let deeper = if !item || of_list { d + 1 } else { d };
                        *by = at(of, deeper) + inputs.map(|c| at(c, 0)).sum::<u32>();
                    }
                }
            }
            // A joint node (a point's constraint program) passes a request
            // back only to the inputs its inverse writes, the point: what
            // else it reads (an attraction's threshold, a target, the place
            // a case's condition chooses) is no
            // path for it, however many ways that reads `e` (#5221).
            let passes = if vector && graph.joint(node) {
                graph.writes(node)
            } else {
                u64::MAX
            };
            for (out, reads) in graph.output_reads(node) {
                // A vector node's output takes the largest count of the
                // inputs it reads; another node's, their sum.
                let vector_k = vector.then(|| {
                    counts
                        .iter()
                        .enumerate()
                        .filter(|&(i, _)| i >= 64 || reads & passes & (1 << i) != 0)
                        .map(|(_, &c)| c)
                        .max()
                        .unwrap_or(0)
                });
                let o = out.index();
                if scratch.count[o][0] == 0 {
                    scratch.touched.push(out);
                }
                for (have, by) in scratch.count[o].iter_mut().zip(by_depth) {
                    *have = (*have).max(vector_k.unwrap_or(by).min(2) as u8);
                }
                for &j in self.readers(out) {
                    if j != node && scratch.seen[j.index()] {
                        scratch.waiting[j.index()] -= 1;
                        if scratch.waiting[j.index()] == 0 {
                            ready.push(j);
                        }
                    }
                }
            }
        }
        scratch.seen_list = downstream;
    }
}
