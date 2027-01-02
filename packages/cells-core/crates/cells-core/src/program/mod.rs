//! The instruction set: what the build emits and a tick runs. This module
//! holds the instruction list and its topological schedule.

use crate::order::InOrder as _;
use crate::sym::engine::too_long;
use crate::sym::{Bracketed, Engine, Handle};

use crate::index::CellIdx;
pub mod card_sort;
pub(crate) mod chart_scale;
pub mod constrain;
pub(crate) mod dists;
pub(crate) mod formula;
mod instr;
// markup-text group
pub mod lorem;
mod ops;
pub(crate) mod plural;
mod range;
pub(crate) mod refuse;
mod scalar;
pub(crate) mod special;
pub mod text_ops;
pub mod texts;
mod vector;

pub use constrain::Target;
pub use instr::{
    BEZIER_POINT_CELLS, ChartDatum, DOMAIN_CELLS, Entries, INTERPOLATE_POINT_CELLS, Instr,
    InstrIdx, MatrixBy, MemoIdx, NormalizeFor, ODE_FIXED, OperandIdx, Operands, PIECE_CELLS, Post,
    SAMPLES, Simplify, SimplifyLevel, SymEntry, SymIdx, SymKind, TapeIdx, TextRead, VecIdx,
    in_domain, sample_at, simplify_level, substitute_post,
};
pub use range::Range;
pub(crate) use scalar::math_pow;
pub use scalar::{
    EQ_TOL, Inverse, MISSING, Op, OpSpec, WHOLE, is_blank_number, is_missing, is_whole, js_round,
    same_number, symbolic, symbolic_handle, symbolic_with_blank, unsymbolic,
};
pub(crate) use scalar::{ln, log10, modulo, nan_max, nan_min};
pub(crate) use scalar::{round_to_decimals, snap_to_integer};
pub use texts::{TextFind, TextMatch, Texts, Typed};
pub use vector::Statistic;
pub(crate) use vector::shape_pivot;
pub use vector::{
    Avoid, Dist, Figure, MAX_PRIME, MAX_PRIME_SPAN, MAX_VEC_IN, Order, PairBy, Pivot, Produced,
    Reduction, Reflex, RegularBy, RigidOpts, Scan, VecOp, fewest_in_sequence, primes_between,
    sequence_count, sequence_index,
};
pub(crate) use vector::{MAX_HYPERGEOMETRIC_DRAWS, forced_draw, into_domain};
pub use vector::{
    MAX_SEQUENCE, WHOLE_STEPS, run_values, sequence_last, sequence_parameters, sequence_values,
    sequence_values_to,
};

/// Whether the mask of what an operator's inverse may write
/// ([`OpSpec::writes`]) has input `k`: its bit, or bit 63 for every input
/// from the 64th on, since an operator that writes so many writes each
/// the same way (a sort's entry, its operand; a math, its references).
pub(crate) fn writes_input(mask: u64, k: usize) -> bool {
    mask & (1 << k.min(63)) != 0
}

/// What a cell's `f64` means: a number, a string id into the document's string
/// table, or an expression handle in the symbolic engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u8)]
pub enum ValueType {
    /// A number.
    #[default]
    Number,
    /// A string id into the document's string table.
    Text,
    /// An expression handle in the symbolic engine.
    Math,
}

/// What a program's symbolic instructions keep between runs: for each, from its
/// [`MemoIdx`], the input values it last ran on and its outputs from that run;
/// with scratch for `SampleTape`.
#[derive(Debug, Clone, Default)]
pub struct SymState {
    memo: Vec<f64>,
    /// The exact number a cell's value is, where a coordinate was written
    /// as one (`1/2`) or a reader typed one into a math lowered to numbers,
    /// and exact arithmetic carried it (ADR 0141): a math handle, beside
    /// the number. Empty unless the document has one.
    pub(crate) exact: crate::fx::FxMap<CellIdx, Exact>,
    /// The value cells of the `<number>`s of a document that writes an
    /// exact number: each a number alone, which has no exact one, and so
    /// what reads it (ADR 0141).
    pub(crate) decimal: crate::fx::HashSet<CellIdx>,
    /// The cells a math as written stops at: a point's coordinate that is
    /// an entry of a math is that math simplified.
    pub(crate) simplified: crate::fx::HashSet<CellIdx>,
    /// How many symbolic steps called the engine (an input had changed).
    #[cfg(feature = "testing")]
    pub runs: u64,
    /// Scratch for `SampleTape`.
    scratch: math_expressions::eval_numeric::formula::Scratch,
}

impl SymState {
    /// Every value the state holds, which may be an engine handle: a root
    /// of reclaiming them (ADR 0142).
    pub(crate) fn values(&self) -> impl Iterator<Item = f64> + '_ {
        self.memo.iter().copied()
    }

    /// The state of `program`'s symbolic instructions before any has run.
    pub fn new(program: &Program) -> Self {
        SymState {
            memo: vec![NEVER; program.memo_len],
            ..Default::default()
        }
    }
}

/// What running a program writes besides its cells: its symbolic
/// instructions' state and the document's engine they call.
pub struct SymRun<'a> {
    /// The symbolic instructions' memo.
    pub state: &'a mut SymState,
    /// The document's symbolic engine.
    pub engine: &'a mut Engine,
    /// The document's strings, which a text-reading instruction reads
    /// and a join adds to (ADR 0053); None where nothing runs one.
    pub texts: Option<Texts<'a>>,
}

impl SymRun<'_> {
    /// The same run, reborrowed for a call.
    pub fn reborrow(&mut self) -> SymRun<'_> {
        SymRun {
            state: self.state,
            engine: self.engine,
            texts: self.texts.as_mut().map(Texts::reborrow),
        }
    }
}

/// Bits no computation produces: a memo that has never run matches no input.
const NEVER: f64 = f64::from_bits(0x7ff8_dead_beef_0001);

/// Instructions in a valid evaluation order: every instruction's inputs are
/// either essential cells or outputs of earlier instructions.
#[derive(Debug, Clone, Default)]
pub struct Program {
    /// The instructions, in schedule order.
    pub instrs: Vec<Instr>,
    /// `producer[cell]` = the instruction writing that cell, or
    /// [`InstrIdx::NONE`] for essential cells and constants. A vector
    /// instruction produces several consecutive cells.
    pub producer: Vec<InstrIdx>,
    /// Every input of a vector or symbolic instruction, indexed by
    /// [`OperandIdx`].
    pub operands: Vec<CellIdx>,
    /// Each symbolic instruction's kind and memo, by [`SymIdx`].
    pub syms: Vec<SymEntry>,
    /// The distinct vector operators, by [`VecIdx`].
    pub vecs: Vec<VecOp>,
    /// How many memo entries its symbolic instructions take ([`SymState`]).
    pub memo_len: usize,
    /// Compiled curves that `SampleTape` instructions run.
    pub tapes: Vec<crate::sym::formula::Curve>,
    /// The words `StyleText` instructions pick among (ADR 0126).
    pub(crate) style_texts: Vec<crate::style::describe::StyleTexts>,
    /// The cells a `fixed` holds, each with its flag cells: a request on
    /// one is dropped while any of its flags is anything but exactly 0 (a
    /// NaN flag, a missing referent, holds). Forward evaluation is
    /// untouched: a held cell still follows what it is computed from.
    pub holds: Holds,
}

/// What a cell needs to be right: what its instruction reads, and the flags
/// that hold it. The one place a cell's dependencies are defined. Evaluation
/// order is not it: a flag is read only when a request arrives.
pub struct Needs<'a> {
    instr: Option<&'a Instr>,
    operands: &'a [CellIdx],
    flags: &'a [CellIdx],
    vecs: &'a [VecOp],
}

impl<'a> Needs<'a> {
    /// What its instruction reads, in its operator's order.
    pub fn inputs(&self) -> impl Iterator<Item = CellIdx> + 'a {
        let operands = self.operands;
        self.instr
            .into_iter()
            .flat_map(move |instr| instr.op.inputs(operands))
    }

    /// What its instruction reads while the cells hold `cells`: of a
    /// choice among branches, the choice and the branch it picks alone, as
    /// a change to any other can't change its output.
    pub fn live_inputs(&self, cells: &[f64]) -> Vec<CellIdx> {
        let inputs: Vec<CellIdx> = self.inputs().collect();
        match self.instr.map(|instr| &instr.op) {
            Some(&Op::Vec(_, _, k, _)) if self.vecs[k.index()].picks() => {
                let picked = self.vecs[k.index()].picked(cells[inputs[0].index()]);
                std::iter::once(inputs[0])
                    .chain(picked.map(|k| inputs[k]))
                    .collect()
            }
            _ => inputs,
        }
    }

    /// Everything it needs: its inputs, then its flags.
    pub fn all(&self) -> impl Iterator<Item = CellIdx> + 'a {
        self.inputs().chain(self.flags.iter().copied())
    }
}

impl Program {
    /// What `cell` needs to be right ([`Needs`]).
    pub fn needs(&self, cell: CellIdx) -> Needs<'_> {
        let instr = self.producer_of(cell).map(|p| &self.instrs[p.index()]);
        Needs {
            instr,
            operands: &self.operands,
            flags: self.holds.flags(cell),
            vecs: &self.vecs,
        }
    }

    /// The instruction writing `cell`, if one does.
    #[inline]
    pub fn producer_of(&self, cell: CellIdx) -> Option<InstrIdx> {
        let p = self.producer[cell.index()];
        (!p.is_none()).then_some(p)
    }

    /// Each cell's producer ([`Program::producer`]) for `instrs` in their
    /// order: [`InstrIdx::NONE`] for a cell none writes.
    pub fn producers(instrs: &[Instr], n_cells: usize) -> Vec<InstrIdx> {
        let mut producer = vec![InstrIdx::NONE; n_cells];
        for (i, ins) in instrs.iter().enumerate() {
            for k in 0..ins.op.n_out() {
                let out = ins.out.index() + k;
                debug_assert!(producer[out].is_none(), "two instructions write one cell");
                producer[out] = InstrIdx::from_index(i);
            }
        }
        producer
    }
}

/// The cells a `fixed` holds, and the flag cells that hold each.
#[derive(Debug, Clone, Default)]
pub struct Holds(crate::fx::HashMap<CellIdx, Vec<CellIdx>>);

impl Holds {
    /// Hold `cell` while `flag` is set.
    pub fn insert(&mut self, cell: CellIdx, flag: CellIdx) {
        let flags = self.0.entry(cell).or_default();
        if !flags.contains(&flag) {
            flags.push(flag);
        }
    }

    /// Whether a request on `cell` is refused, with `cells` as they are.
    #[inline]
    pub fn holds(&self, cell: CellIdx, cells: &[f64]) -> bool {
        !self.0.is_empty()
            && self
                .0
                .get(&cell)
                .is_some_and(|flags| flags.iter().any(|f| cells[f.index()] != 0.0))
    }

    /// The flag cells that hold `cell`.
    pub fn flags(&self, cell: CellIdx) -> &[CellIdx] {
        self.0.get(&cell).map_or(&[], Vec::as_slice)
    }

    /// Every held cell, with its flags.
    pub fn iter(&self) -> impl Iterator<Item = (CellIdx, &[CellIdx])> {
        self.0.iter().map(|(&c, fs)| (c, fs.as_slice()))
    }

    /// Per cell of `cells`, whether a constant flag holds it: one of the
    /// constants `constants` that is set, which no request passes while the
    /// program stands.
    pub fn held_always(&self, cells: &[f64], constants: std::ops::Range<usize>) -> Vec<bool> {
        let mut held = vec![false; cells.len()];
        #[allow(clippy::iter_over_hash_type, reason = "each sets its own cell's entry")]
        for (&c, flags) in &self.0 {
            held[c.index()] = flags
                .iter()
                .any(|f| constants.contains(&f.index()) && cells[f.index()] != 0.0);
        }
        held
    }
}

/// Whether `a` and `b` are one number within roundoff.
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

/// The exact number of cell `c` (ADR 0141), while its value is that number.
fn exact_at(
    exact: &crate::fx::FxMap<CellIdx, Exact>,
    engine: &mut Engine,
    cells: &[f64],
    c: CellIdx,
) -> Option<Exact> {
    let held = *exact.get(&c)?;
    let v = cells.get(c.index()).copied()?;
    is_number_of(engine, held, v).then_some(held)
}

/// The coordinate cell `c` holds as math, for arithmetic with one that is a
/// symbolic number (ADR 0139): the exact number beside it (`π`, #5322), else
/// what `Engine::coordinate_expr` gives.
fn coordinate_at(
    exact: &crate::fx::FxMap<CellIdx, Exact>,
    engine: &mut Engine,
    cells: &[f64],
    c: CellIdx,
) -> Option<math_expressions::Expr> {
    let v = match exact_at(exact, engine, cells, c) {
        Some(held) => engine.symbolic_number(held.number()),
        None => cells[c.index()],
    };
    engine.coordinate_expr(v)
}

/// Whether `v`, a number or a symbolic one, is the number of `held`.
fn is_number_of(engine: &mut Engine, held: Exact, v: f64) -> bool {
    match symbolic_handle(v) {
        Some(h) => engine.equals_syntax(held.number(), Handle::new(h)),
        None => close(engine.evaluate(held.number(), None), v),
    }
}

/// The math beside a number that is one (ADR 0141).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Exact {
    /// As a reader typed it into a math (`1+1`), which that math shows.
    typed: u32,
    /// Simplified: what arithmetic and a coordinate read.
    number: u32,
}

impl Exact {
    /// An exact number no math was typed for.
    pub(crate) fn new(number: Handle) -> Exact {
        Exact {
            typed: number.get(),
            number: number.get(),
        }
    }

    /// The math `typed`, with its number.
    pub(crate) fn of_typed(engine: &mut Engine, typed: Handle) -> Exact {
        Exact {
            typed: typed.get(),
            number: engine.simplify(typed).get(),
        }
    }

    /// The math as typed.
    pub(crate) fn typed(self) -> Handle {
        Handle::new(self.typed)
    }

    /// Its simplified number.
    pub(crate) fn number(self) -> Handle {
        Handle::new(self.number)
    }
}

#[inline(always)]
pub(crate) fn differs(new: f64, old: f64) -> bool {
    new != old
        && !(new.is_nan()
            && old.is_nan()
            && is_missing(new) == is_missing(old)
            && (new.to_bits() == WHOLE.to_bits()) == (old.to_bits() == WHOLE.to_bits())
            && symbolic_handle(new) == symbolic_handle(old))
}

impl Program {
    /// Orders `instrs` topologically. Returns with the program the
    /// instructions on a cycle, or reading one that is, which it leaves out.
    pub fn schedule(
        instrs: Vec<Instr>,
        n_cells: usize,
        operands: Operands,
    ) -> (Program, Vec<Instr>) {
        let Operands {
            cells: operands,
            syms,
            vecs,
            memo_len,
            ..
        } = operands;
        let producer = Program::producers(&instrs, n_cells);
        let in_order = instrs.iter().enumerate().all(|(i, ins)| {
            ins.op.inputs(&operands).all(|input| {
                let p = producer[input.index()];
                p.is_none() || p.index() < i
            })
        });
        if in_order {
            let program = Program {
                instrs,
                producer,
                operands,
                syms,
                vecs,
                memo_len,
                tapes: Vec::new(),
                style_texts: Vec::new(),
                holds: Holds::default(),
            };
            return (program, Vec::new());
        }

        // Kahn's algorithm over instructions, with the dependents lists in
        // compressed-sparse-row form (two counting passes, no per-instruction
        // allocation).
        let n = instrs.len();
        let mut indegree = vec![0u32; n];
        let mut dep_count = vec![0u32; n + 1];
        for ins in instrs.iter() {
            for input in ins.op.inputs(&operands) {
                let p = producer[input.index()];
                if !p.is_none() {
                    dep_count[p.index() + 1] += 1;
                }
            }
        }
        for i in 0..n {
            dep_count[i + 1] += dep_count[i];
        }
        let mut fill = dep_count.clone();
        let mut dependents = vec![InstrIdx::NONE; dep_count[n] as usize];
        for (i, ins) in instrs.iter().enumerate() {
            for input in ins.op.inputs(&operands) {
                let p = producer[input.index()];
                if !p.is_none() {
                    indegree[i] += 1;
                    dependents[fill[p.index()] as usize] = InstrIdx::from_index(i);
                    fill[p.index()] += 1;
                }
            }
        }
        let mut ready: Vec<InstrIdx> = InstrIdx::below(n)
            .filter(|i| indegree[i.index()] == 0)
            .collect();
        ready.reverse();
        let mut order = Vec::with_capacity(n);
        while let Some(i) = ready.pop() {
            order.push(instrs[i.index()]);
            for &d in &dependents[dep_count[i.index()] as usize..dep_count[i.index() + 1] as usize]
            {
                indegree[d.index()] -= 1;
                if indegree[d.index()] == 0 {
                    ready.push(d);
                }
            }
        }
        let mut stuck = Vec::new();
        if order.len() != n {
            stuck.extend((0..n).filter(|&i| indegree[i] > 0).map(|i| instrs[i]));
        }
        let producer = Program::producers(&order, n_cells);
        let program = Program {
            instrs: order,
            producer,
            operands,
            syms,
            vecs,
            memo_len,
            tapes: Vec::new(),
            style_texts: Vec::new(),
            holds: Holds::default(),
        };
        (program, stuck)
    }

    /// Evaluate one instruction into `cells`. With `changed`, outputs whose
    /// value changed are appended (NaN to NaN counts as unchanged).
    #[inline(always)]
    pub fn step(
        &self,
        ins: &Instr,
        sym: &mut SymRun,
        cells: &mut [f64],
        changed: Option<&mut Vec<CellIdx>>,
    ) {
        let out = ins.out.index();
        if let Op::Sym(n, _, s, start) = ins.op {
            let SymEntry { kind, memo } = self.syms[s.index()];
            self.step_sym(kind, start, n as usize, memo, sym, ins.out, cells, changed);
        } else if let Op::Vec(..) = ins.op {
            let mut small = [0.0f64; 16];
            let n = ins.op.n_out();
            // A capped list of many points (an intersection's), a draw of
            // many values and a shuffle of many operands write more; they
            // take the heap.
            let mut large = Vec::new();
            let buf: &mut [f64] = if n <= small.len() {
                &mut small
            } else {
                large.resize(n, 0.0);
                &mut large
            };
            ins.op
                .eval_vec(cells, &self.operands, &self.vecs, &mut buf[..n]);
            if let Op::Vec(_, _, v, _) = ins.op
                && let VecOp::Pair { by, dim } = self.vecs[v.index()]
                && buf[..n].iter().any(|x| x.is_nan())
            {
                let inputs = &self.operands[ins.op.operand_range()];
                symbolic_pair(sym, by, dim as usize, cells, inputs, &mut buf[..n]);
            }
            if let Op::Vec(_, _, v, _) = ins.op
                && let op @ (VecOp::Centroid { .. }
                | VecOp::SegmentMeasures
                | VecOp::CircleCenterPoint
                | VecOp::CircleTwoPointsRadius
                | VecOp::Magnitude) = self.vecs[v.index()]
                && buf[..n].iter().any(|x| x.is_nan())
            {
                let inputs = &self.operands[ins.op.operand_range()];
                symbolic_measures(sym, op, cells, inputs, &mut buf[..n]);
            }
            if let Op::Vec(_, _, v, _) = ins.op
                && let op @ (VecOp::PolarSlope | VecOp::PolarDirection { .. }) =
                    self.vecs[v.index()]
                && buf[..n].iter().any(|x| x.is_nan())
            {
                let inputs = &self.operands[ins.op.operand_range()];
                symbolic_polar(sym, op, cells, inputs, &mut buf[..n]);
            }
            match changed {
                Some(changed) => {
                    for k in 0..n {
                        if differs(buf[k], cells[out + k]) {
                            cells[out + k] = buf[k];
                            changed.push(ins.out.offset(k));
                        }
                    }
                }
                None => cells[out..out + n].copy_from_slice(&buf[..n]),
            }
        } else {
            let mut new = ins.op.eval(cells);
            if let Op::SubCoord(a, b) | Op::MulCoord(a, b) = ins.op
                && new.is_nan()
            {
                new = symbolic_arithmetic(sym, ins.op, cells, [a, b], new);
            }
            match changed {
                Some(changed) => {
                    if differs(new, cells[out]) {
                        cells[out] = new;
                        changed.push(ins.out);
                    }
                }
                None => cells[out] = new,
            }
        }
    }

    /// A symbolic instruction: rerun only if an input value changed since its
    /// last run, then write the outputs of that run.
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn step_sym(
        &self,
        kind: SymKind,
        start: OperandIdx,
        n: usize,
        memo: MemoIdx,
        sym: &mut SymRun,
        out_cell: CellIdx,
        cells: &mut [f64],
        changed: Option<&mut Vec<CellIdx>>,
    ) {
        let out = out_cell.index();
        let n_out = kind.n_out();
        let inputs = self.operands_at(start, n);
        // What makes math of a number makes it of its exact number (ADR
        // 0141): read, while this runs, as a symbolic number is (ADR 0139).
        let mut stood: Vec<(CellIdx, f64)> = Vec::new();
        if !sym.state.exact.is_empty() && kind.makes_math_of_numbers() {
            for &c in inputs {
                if let Some(h) = exact_at(&sym.state.exact, sym.engine, cells, c) {
                    stood.push((c, cells[c.index()]));
                    cells[c.index()] = symbolic(h.typed().get());
                }
            }
        }
        let state = &mut *sym.state;
        let (last, outs) = state.memo[memo.index()..memo.index() + n + n_out].split_at_mut(n);
        // One with no inputs (a derivative of a constant expression, taken
        // at build time) runs once: no input can tell it has not.
        let never_ran = n == 0 && outs.first().is_some_and(|o| o.to_bits() == NEVER.to_bits());
        if never_ran
            || !inputs
                .iter()
                .zip(last.iter())
                .all(|(&c, m)| cells[c.index()].to_bits() == m.to_bits())
        {
            #[cfg(feature = "testing")]
            {
                state.runs += 1;
            }
            for (m, &c) in last.iter_mut().zip(inputs) {
                *m = cells[c.index()];
            }
            if let SymKind::SampleTape { tape } = kind {
                let scratch = &mut state.scratch;
                run_tape(&self.tapes[tape.index()], cells, inputs, outs, scratch);
            } else if let SymKind::StyleText { list } = kind {
                let v = |k: usize| inputs.get(k).map_or(f64::NAN, |c| cells[c.index()]);
                let filled = v(1);
                let words = sym.engine.words();
                let text = self.style_texts[list as usize].pick(
                    v(0),
                    filled != 0.0 && !filled.is_nan(),
                    v(2),
                    words.as_deref(),
                );
                outs[0] = match sym.texts.as_mut() {
                    Some(t) => t.intern(&text),
                    None => f64::NAN,
                };
            } else if kind.reads_text() {
                run_text(sym.engine, sym.texts.as_mut(), kind, cells, inputs, outs);
            } else {
                run_sym(sym.engine, kind, cells, inputs, outs);
            }
            // Only a coordinate, or what a line has of its points or its
            // equation, makes a
            // symbolic number; a NaN any other
            // instruction computes is the plain one, whatever bits the
            // arithmetic left in it (ADR 0139).
            if !matches!(
                kind,
                SymKind::Coordinate
                    | SymKind::EntryNumber
                    | SymKind::LineCoeffs
                    | SymKind::LineMath { .. }
            ) {
                for o in outs.iter_mut() {
                    *o = scalar::unsymbolic(*o);
                }
            }
        }
        for &(c, v) in stood.iter().rev() {
            cells[c.index()] = v;
        }
        match changed {
            Some(changed) => {
                for (k, &v) in outs.iter().enumerate() {
                    if differs(v, cells[out + k]) {
                        cells[out + k] = v;
                        changed.push(out_cell.offset(k));
                    }
                }
            }
            None => cells[out..out + n_out].copy_from_slice(outs),
        }
    }

    /// Make the words of each `StyleText` again from `tables`, and forget
    /// what each last ran on in `state`, so the next run picks again
    /// (ADR 0126: a reader's styles, given after the load).
    pub(crate) fn restyle(&mut self, tables: &crate::style::StyleTables, state: &mut SymState) {
        for texts in &mut self.style_texts {
            *texts = texts.remade(tables);
        }
        for instr in &self.instrs {
            if let Op::Sym(n, _, s, _) = instr.op
                && let SymKind::StyleText { .. } = self.syms[s.index()].kind
            {
                let memo = self.syms[s.index()].memo.index();
                for m in &mut state.memo[memo..memo + n as usize] {
                    *m = NEVER;
                }
            }
        }
    }

    /// The vector operator `op` runs, if it is one.
    pub fn vec_op(&self, op: &Op) -> Option<VecOp> {
        match *op {
            Op::Vec(_, _, v, _) => Some(self.vecs[v.index()]),
            _ => None,
        }
    }

    /// The symbolic kind `op` runs, if it is one.
    pub fn sym_kind(&self, op: &Op) -> Option<SymKind> {
        match *op {
            Op::Sym(_, _, s, _) => Some(self.syms[s.index()].kind),
            _ => None,
        }
    }

    /// The `n` input cells parked from `start`.
    #[inline(always)]
    pub fn operands_at(&self, start: OperandIdx, n: usize) -> &[CellIdx] {
        &self.operands[start.index()..start.index() + n]
    }

    /// Evaluate one instruction's outputs into `out` without writing cells.
    pub fn eval_into(&self, ins: &Instr, sym: &mut SymRun, cells: &[f64], out: &mut [f64]) {
        let mut scratch = cells.to_vec();
        self.step(ins, sym, &mut scratch, None);
        out.copy_from_slice(&scratch[ins.out.index()..ins.out.index() + ins.op.n_out()]);
    }

    /// Recompute every derived cell, appending the indices whose value
    /// changed to `changed`. NaN to NaN counts as unchanged.
    #[inline(never)]
    pub fn run_all_tracking(
        &self,
        sym: &mut SymRun,
        cells: &mut [f64],
        changed: &mut Vec<CellIdx>,
    ) {
        for ins in &self.instrs {
            self.step(ins, sym, cells, Some(changed));
            if self.has_exact(ins, sym.state) {
                self.carry_exact(ins, sym, cells, Some(changed));
            }
        }
    }

    /// Recompute every derived cell in schedule order.
    #[inline]
    pub fn run_all(&self, sym: &mut SymRun, cells: &mut [f64]) {
        for ins in &self.instrs {
            self.step(ins, sym, cells, None);
            if self.has_exact(ins, sym.state) {
                self.carry_exact(ins, sym, cells, None);
            }
        }
    }

    /// Whether what `ins` wrote may have an exact number: some cell has one,
    /// or `ins` reads a coordinate from a math, which may hold one (`2e`).
    #[inline(always)]
    pub(crate) fn has_exact(&self, ins: &Instr, state: &SymState) -> bool {
        !state.exact.is_empty()
            || matches!(
                self.sym_kind(&ins.op),
                Some(SymKind::Coordinate | SymKind::EntryNumber)
            )
    }

    /// The exact number of what `ins`, just run, wrote (ADR 0141): scalar
    /// arithmetic over cells one of which has one computes its output's in
    /// the engine, and any other instruction's output has none. An output
    /// whose exact number changed counts as changed (`5/2` to `2.5`): what
    /// shows it is shown again. Nothing runs while no cell has one.
    #[cold]
    #[inline(never)]
    pub(crate) fn carry_exact(
        &self,
        ins: &Instr,
        sym: &mut SymRun,
        cells: &[f64],
        changed: Option<&mut Vec<CellIdx>>,
    ) {
        let SymRun { state, engine, .. } = sym;
        let exact = &mut state.exact;
        // A pair's ends from a point and an offset: a vector's head is its
        // tail plus its displacement, its tail its head less it, as math
        // where one of them has an exact number (`π`, #5322).
        if let Some(VecOp::Pair {
            by: by @ (PairBy::Offset | PairBy::Back),
            dim,
        }) = self.vec_op(&ins.op)
        {
            let inputs: Vec<CellIdx> = ins.op.inputs(&self.operands).collect();
            let d = dim as usize;
            if inputs.len() != 2 * d {
                return;
            }
            let mut changed = changed;
            let number = |c: CellIdx| cells.get(c.index()).copied().unwrap_or(f64::NAN);
            for j in 0..d {
                let (p, q) = (inputs[j], inputs[d + j]);
                let (a, b) = (ins.out.offset(j), ins.out.offset(d + j));
                // Offset: (P, P + Q); Back: (P - Q, P).
                let (kept, made, op) = match by {
                    PairBy::Offset => (a, b, '+'),
                    _ => (b, a, '-'),
                };
                let xp = exact_at(exact, engine, cells, p);
                let xq = exact_at(exact, engine, cells, q);
                let same = xp.filter(|&h| is_number_of(engine, h, number(kept)));
                let sum = (xp.is_some() || xq.is_some())
                    .then(|| {
                        let (x, y) = (xp.map(Exact::number), xq.map(Exact::number));
                        engine.exact_math_arith(op, (x, number(p)), (y, number(q)))
                    })
                    .flatten()
                    .filter(|&h| close(engine.evaluate(h, None), number(made)))
                    .map(Exact::new);
                for (out, now) in [(kept, same), (made, sum)] {
                    let now = now.filter(|_| !state.decimal.contains(&out));
                    let old = match now {
                        Some(h) => exact.insert(out, h),
                        None => exact.remove(&out),
                    };
                    let same = match (old, now) {
                        (Some(x), Some(y)) => x == y || engine.equals_syntax(x.typed(), y.typed()),
                        (None, None) => true,
                        _ => false,
                    };
                    if !same && let Some(changed) = changed.as_deref_mut() {
                        changed.push(out);
                    }
                }
            }
            return;
        }
        let ops: Option<(char, CellIdx, Option<CellIdx>)> = match ins.op {
            Op::Add(a, b) => Some(('+', a, Some(b))),
            Op::Sub(a, b) | Op::SubCoord(a, b) => Some(('-', a, Some(b))),
            Op::Mul(a, b) | Op::MulCoord(a, b) => Some(('*', a, Some(b))),
            Op::Div(a, b) | Op::Slope(a, b) => Some(('/', a, Some(b))),
            Op::RSub(a, b) => Some(('-', b, Some(a))),
            Op::RDiv(a, b) => Some(('/', b, Some(a))),
            Op::Negate(a) | Op::NegSlope(a) => Some(('n', a, None)),
            Op::Copy(a) | Op::Shown(a) | Op::NumberOrMath(a, _) => Some(('=', a, None)),
            // The one a choice shows is as it is.
            Op::Vec(n, _, v, start) if self.vecs[v.index()].picks() => {
                let inputs = self.operands_at(start, n as usize);
                (self.vecs[v.index()].picked(cells[inputs[0].index()]))
                    .map(|k| ('=', inputs[k], None))
            }
            _ => None,
        };
        let out = ins.out;
        let ops = ops.filter(|_| !state.decimal.contains(&out));
        // A coordinate read from a math that is no plain number (`2e`,
        // `1/3`) is that math, simplified, beside its number.
        let entry = matches!(self.sym_kind(&ins.op), Some(SymKind::EntryNumber));
        let of_math = ((entry || matches!(self.sym_kind(&ins.op), Some(SymKind::Coordinate)))
            && !state.decimal.contains(&out)
            && (cells[out.index()].is_finite()
                || entry && symbolic_handle(cells[out.index()]).is_some()))
        .then(|| ins.op.inputs(&self.operands).next())
        .flatten()
        .and_then(|c| handle(cells[c.index()]));
        let now = ops.and_then(|(op, a, b)| {
            let x = exact_at(exact, engine, cells, a);
            let (x, y) = (
                // A coordinate computed from a math (`$k+1`): the math.
                match ins.op {
                    Op::NumberOrMath(_, math) if x.is_none() => {
                        exact_at(exact, engine, cells, math)
                    }
                    _ => x,
                },
                b.and_then(|b| exact_at(exact, engine, cells, b)),
            );
            if x.is_none() && y.is_none() {
                return None;
            }
            let number = |c: CellIdx| cells.get(c.index()).copied().unwrap_or(f64::NAN);
            if op == '=' {
                let x = x.filter(|&h| is_number_of(engine, h, number(out)));
                if !state.simplified.contains(&out) {
                    return x;
                }
                // What is no number is the symbolic one its cell holds.
                return x
                    .filter(|_| number(out).is_finite())
                    .and_then(|h| engine.exact_of(h.number()))
                    .map(Exact::new);
            }
            let (x, y) = (x.map(Exact::number), y.map(Exact::number));
            let h = match (op, b) {
                ('n', _) => engine.exact_arith('n', (x, number(a)), (None, f64::NAN)),
                (op, Some(b)) => engine.exact_arith(op, (x, number(a)), (y, number(b))),
                _ => None,
            }?;
            close(engine.evaluate(h, None), number(out)).then_some(Exact::new(h))
        });
        let now = now.or_else(|| {
            let h = of_math?;
            if entry && !engine.is_signed_number(h) {
                return Some(Exact::of_typed(engine, h));
            }
            Some(Exact::new(engine.exact_of(h)?))
        });
        for k in 1..ins.op.n_out() {
            exact.remove(&out.offset(k));
        }
        let old = match now {
            Some(h) => exact.insert(out, h),
            None => exact.remove(&out),
        };
        // A new handle for the same math is no change.
        let same = match (old, now) {
            (Some(a), Some(b)) => a == b || engine.equals_syntax(a.typed(), b.typed()),
            (None, None) => true,
            _ => false,
        };
        if !same
            && let Some(changed) = changed
            && changed.last() != Some(&out)
        {
            changed.push(out);
        }
    }

    /// Whether any input of `ins` differs between two cell arrays.
    #[inline]
    pub fn any_input_differs(&self, ins: &Instr, a: &[f64], b: &[f64]) -> bool {
        ins.op
            .inputs(&self.operands)
            .any(|c| differs(a[c.index()], b[c.index()]))
    }

    /// How many instructions it has.
    pub fn len(&self) -> usize {
        self.instrs.len()
    }

    /// Whether it has no instruction.
    pub fn is_empty(&self) -> bool {
        self.instrs.is_empty()
    }
}

/// A compiled curve: inputs are `xmin`, `xmax`, then the parameters.
fn run_tape(
    tape: &crate::sym::formula::Curve,
    cells: &[f64],
    inputs: &[CellIdx],
    out: &mut [f64],
    scratch: &mut math_expressions::eval_numeric::formula::Scratch,
) {
    let (lo, hi) = (cells[inputs[0].index()], cells[inputs[1].index()]);
    if !lo.is_finite() || !hi.is_finite() {
        out.fill(f64::NAN);
        return;
    }
    let mut xs = [0.0f64; SAMPLES];
    for (i, x) in xs.iter_mut().enumerate() {
        *x = sample_at(lo, hi, i);
    }
    // The variable's place first, then the parameters.
    let at: Vec<f64> = inputs[1..].iter().map(|&c| cells[c.index()]).collect();
    tape.eval_many(&at, &xs, out, scratch);
}

/// The most terms a math sequence whose `exclude` reads a value makes
/// ([`SymKind::SequenceTermsLeft`]): each entry counts them from the
/// first, so more is missing. `plan_maths` refuses a literal length past it.
pub(crate) const MAX_MATH_TERMS: usize = 1000;

/// A math sequence's terms less those equal to an exclude
/// ([`SymKind::SequenceTermsLeft`]): from `[length, from, step]`, how many
/// are left, or with `wanted` the `wanted`-th of them (from 1), the missing
/// value past them; a `from` or `step` that is no value, or a length that
/// is no whole number, the missing value.
fn terms_left(
    engine: &mut Engine,
    [length, from, step]: [f64; 3],
    excludes: &[f64],
    wanted: Option<f64>,
) -> f64 {
    let math = |engine: &mut Engine, v: f64| match handle(v) {
        Some(h) => Some(h),
        None if v.is_finite() => Some(engine.num(v)),
        None => None,
    };
    let (Some(from), Some(step)) = (math(engine, from), math(engine, step)) else {
        return MISSING;
    };
    if !(length.fract() == 0.0 && length >= 0.0 && length <= MAX_MATH_TERMS as f64) {
        return MISSING;
    }
    if wanted.is_some_and(|k| !(k.fract() == 0.0 && k >= 1.0)) {
        return MISSING;
    }
    let excludes: Vec<Handle> = excludes.iter().filter_map(|&x| math(engine, x)).collect();
    let (f, s) = (engine.text(from), engine.text(step));
    let mut left = 0.0;
    for k in 0..length as usize {
        let term = if k == 0 {
            from
        } else {
            match engine.parse(&format!("({f})+({s})*({k})")) {
                Ok(h) => {
                    let e = engine.expand(h);
                    engine.simplify(e)
                }
                Err(_) => return MISSING,
            }
        };
        if excludes.iter().any(|&x| engine.equals(x, term)) {
            continue;
        }
        left += 1.0;
        if wanted == Some(left) {
            return term.to_value();
        }
    }
    if wanted.is_some() { MISSING } else { left }
}

pub(crate) fn handle(v: f64) -> Option<Handle> {
    (!v.is_nan()).then_some(Handle::from_value(v))
}

/// The math input 0 holds, else, where a second input is given, the
/// number it holds: a math lowered to a number has no math of its own
/// (`expr` NaN) and its number in `value`.
fn shaped(engine: &mut Engine, cells: &[f64], inputs: &[CellIdx]) -> Option<Handle> {
    let v = |k: usize| inputs.get(k).map_or(f64::NAN, |c| cells[c.index()]);
    handle(v(0)).or_else(|| v(1).is_finite().then(|| engine.num(v(1))))
}

/// One symbolic operation. A NaN handle, missing or a blank input's, is a
/// blank expression: evaluating it gives the missing value, comparing it
/// gives 0 (ADR 0046).
/// A pair's ends where a coordinate is a symbolic number: the math the
/// current core computes, `1 + a` for a tail `1` and a displacement `a`
/// (ADR 0139), in the place of NaN. An end it passes on as it is keeps
/// what it passes.
#[cold]
#[inline(never)]
fn symbolic_pair(
    sym: &mut SymRun,
    by: PairBy,
    d: usize,
    cells: &[f64],
    inputs: &[CellIdx],
    out: &mut [f64],
) {
    for j in 0..d {
        let (p, q) = (cells[inputs[j].index()], cells[inputs[d + j].index()]);
        if symbolic_handle(p).is_none() && symbolic_handle(q).is_none() {
            continue;
        }
        let mut at = |k: usize| coordinate_at(&sym.state.exact, sym.engine, cells, inputs[k]);
        let (Some(p), Some(q)) = (at(j), at(d + j)) else {
            continue;
        };
        let (a, b) = vector::pair_math(by, p, q);
        let v = VecOp::Pair { by, dim: d as u8 };
        for (k, e) in [(j, a), (d + j, b)] {
            if v.passes(k).is_none() && out[k].is_nan() {
                out[k] = sym.engine.coordinate_value(&e);
            }
        }
    }
}

/// A segment's or a polygon's midpoint, and the length of a segment, of a
/// vector or of a circle's radius to a point of it, over coordinates where one is a symbolic number, as math, in the place of
/// NaN (ADR 0139): `(a + 3)/2`, `sqrt((3 - a)^2 + 4)`. A slope stays the
/// blank (lineSegment.slope).
#[cold]
#[inline(never)]
fn symbolic_measures(
    sym: &mut SymRun,
    op: VecOp,
    cells: &[f64],
    inputs: &[CellIdx],
    out: &mut [f64],
) {
    use crate::sym::engine::number;
    use math_expressions::Expr;
    let v = |k: usize| cells[inputs[k].index()];
    if op == VecOp::Magnitude {
        let inp: [f64; 5] = std::array::from_fn(v);
        let Some(xs) = vector::magnitude_of(&inp) else {
            return;
        };
        if is_missing(out[0]) || !xs.iter().any(|&x| symbolic_handle(x).is_some()) {
            return;
        }
        let squares = xs.iter().map(|&x| {
            // The input it is, whose exact number it reads.
            let at = inp.iter().position(|v| v.to_bits() == x.to_bits());
            let x = match at {
                Some(k) => coordinate_at(&sym.state.exact, sym.engine, cells, inputs[k])?,
                None => sym.engine.coordinate_expr(x)?,
            };
            Some(Expr::Pow(Box::new(x), Box::new(number(2.0))))
        });
        if let Some(squares) = squares.collect::<Option<Vec<Expr>>>() {
            let length = crate::sym::engine::apply("sqrt", Expr::Add(squares));
            out[0] = sym.engine.coordinate_value(&length);
        }
        return;
    }
    // A circle on one through point, its center the radius below it. Through
    // two points it has no center as math.
    if op == VecOp::CircleTwoPointsRadius {
        let same = |k: usize| v(k).to_bits() == v(k + 2).to_bits();
        if same(0) && same(1) {
            out[0] = v(0);
            let (y, r) = (inputs[1], inputs[4]);
            out[1] = symbolic_arithmetic(sym, Op::SubCoord(y, r), cells, [y, r], v(1) - v(4));
        }
        return;
    }
    let n = match op {
        VecOp::Centroid { n } => n as usize,
        _ => 2,
    };
    if !(0..2 * n).any(|k| symbolic_handle(v(k)).is_some()) {
        return;
    }
    // Every coordinate as math, or nothing: a blank one is no number to
    // compute with.
    let Some(xs) = (0..2 * n)
        .map(|k| coordinate_at(&sym.state.exact, sym.engine, cells, inputs[k]))
        .collect::<Option<Vec<Expr>>>()
    else {
        return;
    };
    let pow2 = |e: Expr| Expr::Pow(Box::new(e), Box::new(number(2.0)));
    let minus = |a: &Expr, b: &Expr| Expr::Add(vec![a.clone(), Expr::Neg(Box::new(b.clone()))]);
    match op {
        VecOp::Centroid { .. } => {
            for j in 0..2 {
                if out[j].is_nan() {
                    let sum = Expr::Add((0..n).map(|i| xs[2 * i + j].clone()).collect());
                    let mean = Expr::Div(Box::new(sum), Box::new(number(n as f64)));
                    out[j] = sym.engine.coordinate_value(&mean);
                }
            }
        }
        _ => {
            let k = if op == VecOp::CircleCenterPoint { 2 } else { 1 };
            if out[k].is_nan() && !is_missing(out[k]) {
                let sum = Expr::Add(vec![
                    pow2(minus(&xs[2], &xs[0])),
                    pow2(minus(&xs[3], &xs[1])),
                ]);
                out[k] = sym
                    .engine
                    .coordinate_value(&crate::sym::engine::apply("sqrt", sum));
            }
        }
    }
}

/// The inverse of a mean of points where a coordinate of it is a symbolic
/// number: every point moved by what the mean is asked to, less what it is,
/// as math (`(q + 8)/2`, #3441). `now` is the points and their mean; false
/// where a coordinate asked, or one it moves, is a blank.
#[cold]
#[inline(never)]
pub(crate) fn translate_as_math(
    engine: &mut Engine,
    [points, mean]: [&[f64]; 2],
    asked: &[Option<f64>],
    cells: &[CellIdx],
    out: &mut Produced,
) -> bool {
    use math_expressions::Expr;
    let mut moved = points.to_vec();
    for j in 0..2 {
        let Some(to) = asked[j] else {
            continue;
        };
        let (Some(to), Some(from)) = (engine.coordinate_expr(to), engine.coordinate_expr(mean[j]))
        else {
            return false;
        };
        let by = Expr::Add(vec![to, Expr::Neg(Box::new(from))]);
        for x in moved.iter_mut().skip(j).step_by(2) {
            let Some(at) = engine.coordinate_expr(*x) else {
                return false;
            };
            *x = engine.coordinate_value(&Expr::Add(vec![at, by.clone()]));
        }
    }
    out.group(
        (cells.as_chunks::<2>().0.iter())
            .zip(moved.as_chunks::<2>().0)
            .map(|(&cells, &values)| crate::PointRequest { cells, values })
            .collect(),
    );
    true
}

/// The second point of a line by its slope or its direction, where the
/// first has a symbolic number: that number and the displacement, as math
/// (`b + 0.894`), in the place of NaN (ADR 0139). One the slope or the
/// direction gives no displacement for stays.
#[cold]
#[inline(never)]
fn symbolic_polar(sym: &mut SymRun, op: VecOp, cells: &[f64], inputs: &[CellIdx], out: &mut [f64]) {
    let mut from: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
    let first = [from[0], from[1]];
    if first.iter().all(|&x| symbolic_handle(x).is_none()) {
        return;
    }
    // How far it goes: where it is from the origin.
    from[..2].fill(0.0);
    let mut moved = [0.0; 2];
    op.eval(&from, &mut moved);
    for k in 0..2 {
        if out[k].is_nan()
            && let (Some(x), Some(d)) = (
                coordinate_at(&sym.state.exact, sym.engine, cells, inputs[k]),
                sym.engine.coordinate_expr(moved[k]),
            )
        {
            out[k] = sym
                .engine
                .coordinate_value(&math_expressions::Expr::Add(vec![x, d]));
        }
    }
}

/// `a - b` of two coordinates, or the product of a length and a number,
/// where either is a symbolic number, as math (ADR 0139); `nan`, the number
/// computed, where neither is or one is no coordinate.
#[cold]
#[inline(never)]
fn symbolic_arithmetic(sym: &mut SymRun, op: Op, cells: &[f64], at: [CellIdx; 2], nan: f64) -> f64 {
    use crate::sym::engine::number;
    use math_expressions::{Expr, MathConst};
    let [a, b] = at.map(|c| cells[c.index()]);
    if symbolic_handle(a).is_none() && symbolic_handle(b).is_none() {
        return nan;
    }
    let [x, y] = at.map(|c| coordinate_at(&sym.state.exact, sym.engine, cells, c));
    let (Some(x), Some(y)) = (x, y) else {
        return nan;
    };
    let e = match op {
        // A circle's `2 pi r` and `pi r^2`, by the name of pi.
        Op::MulCoord(..) => {
            let pi = || Expr::Const(MathConst::Pi);
            if b == std::f64::consts::PI {
                Expr::Mul(vec![pi(), x])
            } else if b == std::f64::consts::TAU {
                Expr::Mul(vec![number(2.0), pi(), x])
            } else {
                Expr::Mul(vec![y, x])
            }
        }
        _ => Expr::Add(vec![x, Expr::Neg(Box::new(y))]),
    };
    sym.engine.coordinate_value(&e)
}

/// The entry a cell of value `x` gives a tuple or a list, `math` where the
/// cell holds a math: a coordinate that is no number is its math (ADR
/// 0139), a missing value or a math cell's none the blank, and a number with
/// no value `NaN` (VALUES-2.3).
fn entry_math(engine: &mut Engine, x: f64, math: bool) -> Handle {
    if let Some(h) = symbolic_handle(x) {
        Handle::new(h)
    } else if is_missing(x) || math && x.is_nan() {
        engine.blank()
    } else if math {
        Handle::from_value(x)
    } else {
        engine.num(x)
    }
}

/// The math `kind`, of one output, makes of the constants `inputs`: what
/// a load checks before anything is built. None for no math.
pub(crate) fn math_of_constants(
    engine: &mut Engine,
    kind: SymKind,
    inputs: &[f64],
) -> Option<Handle> {
    let at: Vec<CellIdx> = CellIdx::below(inputs.len()).collect();
    let mut out = vec![MISSING; kind.n_out()];
    run_sym(engine, kind, inputs, &at, &mut out);
    handle(out[0])
}

fn run_sym(engine: &mut Engine, kind: SymKind, cells: &[f64], inputs: &[CellIdx], out: &mut [f64]) {
    let v = |k: usize| cells[inputs[k].index()];
    match kind {
        // Only while the value is missing; NaN, the numeric math's
        // expression, otherwise (ADR 0046).
        SymKind::InstantiateBlank { .. } if !is_missing(v(0)) => out[0] = f64::NAN,
        SymKind::Instantiate { template, post } | SymKind::InstantiateBlank { template, post } => {
            let h = engine.instantiate(template, cells);
            let h = match post {
                // Over numbers, the number (ADR 0095).
                Post::NumberOverNumbers { .. } => engine
                    .number_of_numbers(template, h, cells)
                    .unwrap_or_else(|| post.apply(engine, h)),
                _ => post.apply(engine, h),
            };
            out[0] = h.to_value();
        }
        // A missing or blank expression evaluates to the missing value: a
        // number cannot hold a blank (VALUES-2.3, ADR 0046).
        SymKind::Evaluate => out[0] = handle(v(0)).map_or(MISSING, |h| engine.evaluate(h, None)),
        // An entry's math as written is beside it (`carry_exact`).
        SymKind::Coordinate | SymKind::EntryNumber => {
            out[0] = handle(v(0)).map_or(MISSING, |h| {
                let x = engine.evaluate(h, None);
                if x.is_nan() && !engine.is_the_blank(h) {
                    // Simplified, as the current core simplifies each
                    // coordinate (`Point.js`): `1/3 + 0y` is 1/3 (#4846).
                    let h = engine.simplify(h);
                    let x = engine.evaluate(h, None);
                    if x.is_nan() {
                        engine.symbolic_number(h)
                    } else {
                        x
                    }
                } else {
                    x
                }
            })
        }
        SymKind::Subset { part, inequalities } => {
            out[0] = handle(v(0)).map_or(f64::NAN, |h| {
                engine
                    .subset(h, handle(v(1)), part, inequalities)
                    .to_value()
            })
        }
        SymKind::EvalAt => {
            out[0] = handle(v(0)).map_or(MISSING, |h| engine.evaluate(h, Some(("x", v(1)))))
        }
        SymKind::Derivative => {
            out[0] = handle(v(0)).map_or(f64::NAN, |h| engine.derivative(h, "x").to_value())
        }
        SymKind::PlaceMath { n } => {
            let place = v(0);
            out[0] = (place.fract() == 0.0 && place >= 1.0 && place <= f64::from(n))
                .then(|| v(1 + place as usize))
                .filter(|&x| !is_missing(x) && !x.is_nan())
                .unwrap_or_else(|| v(1));
        }
        SymKind::MathPlace { n } => {
            out[0] = match handle(v(0)) {
                Some(h) if !engine.is_blank(h) => (0..n as usize)
                    .find(|&i| handle(v(1 + i)).is_some_and(|c| engine.equals_syntax(h, c)))
                    .map_or(0.0, |i| (i + 1) as f64),
                _ => 0.0,
            };
        }
        SymKind::NumberPlace { n } => {
            let x = v(0);
            out[0] = if x.is_nan() {
                0.0
            } else {
                (0..n as usize)
                    .find(|&i| v(1 + i) == x)
                    .map_or(0.0, |i| (i + 1) as f64)
            };
        }
        SymKind::Equals | SymKind::EqualsSyntax => {
            out[0] = match (handle(v(0)), handle(v(1))) {
                (Some(a), Some(b)) => {
                    let eq = if kind == SymKind::Equals {
                        engine.equals(a, b)
                    } else {
                        engine.equals_syntax(a, b)
                    };
                    if eq { 1.0 } else { 0.0 }
                }
                _ => 0.0,
            }
        }
        SymKind::Entry => {
            out[0] = handle(v(0))
                .and_then(|h| engine.entry(h, v(1)))
                .map_or(MISSING, Handle::to_value)
        }
        // Arithmetic on tuples is the tuple it gives (#5745).
        SymKind::CoordEntry { point } => {
            out[0] = handle(v(0))
                .map(|h| engine.as_tuple(h))
                .filter(|&h| engine.is_coordinates(h))
                // A number is no point, as one written is none
                // (polygon.vertex-not-a-point, #5965).
                .filter(|&h| !point || engine.has_entries(h) || engine.evaluate(h, None).is_nan())
                .and_then(|h| engine.entry(h, v(1)))
                .map_or(MISSING, Handle::to_value);
        }
        SymKind::CoordCount => {
            // What a function applied in it gives has that one's outputs.
            out[0] = handle(v(0))
                .map(|h| crate::sym::applied::written_out(engine, h))
                .map(|h| engine.as_tuple(h))
                .filter(|&h| engine.is_coordinates(h))
                .map_or(1.0, |h| engine.count(h) as f64)
        }
        SymKind::EntryInside { coordinate } => {
            out[0] = handle(v(0))
                .and_then(|h| match coordinate {
                    true => engine.coordinate(h, v(1)),
                    false if engine.has_entries(h) => engine.entry(h, v(1)),
                    false => None,
                })
                .map_or(MISSING, Handle::to_value)
        }
        SymKind::SequenceTermsLeft { n_exclude, count } => {
            let at = usize::from(!count);
            let excludes: Vec<f64> = (0..n_exclude as usize).map(|j| v(at + 3 + j)).collect();
            let wanted = (!count).then(|| v(0));
            out[0] = terms_left(engine, [v(at), v(at + 1), v(at + 2)], &excludes, wanted);
        }
        SymKind::SequenceTerm => {
            let k = v(0);
            let from = match handle(v(1)) {
                Some(h) => Some(h),
                None if v(1).is_finite() => Some(engine.num(v(1))),
                None => None,
            };
            let step = match handle(v(2)) {
                Some(h) => Some(h),
                None if v(2).is_finite() => Some(engine.num(v(2))),
                None => None,
            };
            out[0] = match (from, step) {
                (Some(f), _) if k == 1.0 => f.to_value(),
                (Some(f), Some(s)) if k.fract() == 0.0 && k > 1.0 => {
                    let text = format!("({})+({})*({})", engine.text(f), engine.text(s), k - 1.0);
                    match engine.parse(&text) {
                        Ok(h) => {
                            let e = engine.expand(h);
                            engine.simplify(e).to_value()
                        }
                        Err(_) => MISSING,
                    }
                }
                _ => MISSING,
            };
        }
        SymKind::Count => out[0] = handle(v(0)).map_or(1.0, |h| engine.count(h) as f64),
        SymKind::ListItem => {
            out[0] = handle(v(0))
                .and_then(|h| engine.list_item(h, v(1)))
                .map_or(MISSING, Handle::to_value)
        }
        SymKind::PointInSpace => {
            out[0] = match handle(v(0)) {
                Some(h) => crate::sym::math_ops::point_in_space(engine, h, v(1)).to_value(),
                None => v(0),
            }
        }
        // The missing value has no entries; a NaN that is no handle is
        // one, as a number is (ADR 0063).
        SymKind::LineEquation { coeffs } => {
            let name = |k: usize| handle(v(k)).and_then(|h| engine.symbol(h));
            let at = if coeffs { 3 } else { 4 };
            let (vx, vy) = (
                name(at).unwrap_or_else(|| "x".into()),
                name(at + 1).unwrap_or_else(|| "y".into()),
            );
            let same = |a: f64, b: f64| a == b || (a.is_nan() && b.is_nan());
            let written = coeffs && (0..3).all(|k| same(v(k), v(6 + k)));
            out[0] = if written && handle(v(5)).is_some() {
                v(5)
            } else if coeffs {
                engine
                    .line_equation_of([v(0), v(1), v(2)], &vx, &vy)
                    .to_value()
            } else {
                engine
                    .line_equation([v(0), v(1), v(2), v(3)], &vx, &vy)
                    .to_value()
            };
        }
        SymKind::LineMath { of, coeffs } => {
            out[0] = if coeffs {
                engine.line_math_of_coeffs([v(0), v(1), v(2)], of)
            } else {
                engine.line_math([v(0), v(1), v(2), v(3)], of)
            }
        }
        SymKind::SlopeIntercept => {
            let name = |k: usize| handle(v(k)).and_then(|h| engine.variable_name(h));
            let (vx, vy) = (
                name(2).unwrap_or_else(|| "x".into()),
                name(3).unwrap_or_else(|| "y".into()),
            );
            out[0] = engine.slope_intercept(v(0), v(1), &vx, &vy).to_value();
        }
        SymKind::MathNumber => {
            out[0] = match handle(v(0)) {
                Some(h) => engine.number_math(h).to_value(),
                None if is_missing(v(1)) => MISSING,
                None => engine.num(v(1)).to_value(),
            };
        }
        SymKind::AsWritten => {
            out[0] = match handle(v(0)).or_else(|| handle(v(1))) {
                Some(h) => h.to_value(),
                None if is_missing(v(2)) => MISSING,
                None => engine.num(v(2)).to_value(),
            };
        }
        SymKind::MathIs { numeric } => {
            let form = handle(v(2)).filter(|_| !numeric);
            let yes = match handle(v(0)).or(form) {
                Some(h) if numeric => engine.evaluate(h, None).is_finite(),
                Some(h) => engine.is_number(h),
                // A value lowered to a number (no math of its own) is one.
                // A symbolic one is its math's.
                None => match scalar::symbolic_handle(v(1)) {
                    Some(h) => engine
                        .evaluate(crate::sym::Handle::new(h), None)
                        .is_finite(),
                    None => v(1).is_finite(),
                },
            };
            out[0] = if yes { 1.0 } else { 0.0 };
        }
        SymKind::IsTrue => {
            out[0] = handle(v(0)).map_or(MISSING, |h| {
                f64::from(matches!(engine.expr(h), math_expressions::Expr::Bool(true)))
            })
        }
        SymKind::NumberAsMath { symbolic, .. } => {
            out[0] = if is_missing(v(0)) {
                MISSING
            } else if let Some(h) = scalar::symbolic_handle(v(0)).filter(|_| symbolic) {
                // A symbolic number is its math (ADR 0139).
                f64::from(h)
            } else {
                engine.num(v(0)).to_value()
            };
        }
        SymKind::NumberAsWritten { symbolic } => {
            let value = v(0);
            let as_number = || {
                (!is_missing(value)).then(|| {
                    scalar::symbolic_handle(value)
                        .filter(|_| symbolic)
                        .map(f64::from)
                })
            };
            let form = handle(v(1)).or_else(|| handle(v(2)));
            // Its text no longer says its value once a value is written
            // over a literal (`2/4` set to 7).
            let form = form.filter(|&h| engine.is_short(h)).filter(|&h| {
                let of = engine.evaluate(h, None);
                !value.is_finite() || (of - value).abs() <= 1e-12 * value.abs().max(1.0)
            });
            out[0] = match (as_number(), form) {
                // A symbolic number's own form is its math simplified, or
                // expanded (`<math simplify>3</math>` set to `y + y`); one that
                // is a number is the text it was written over.
                (Some(Some(_)), Some(h)) if !engine.evaluate(h, None).is_finite() => h.to_value(),
                (Some(Some(h)), _) => h,
                (_, Some(h)) => h.to_value(),
                (None, None) => MISSING,
                (Some(None), None) => engine.num(value).to_value(),
            };
        }
        SymKind::MaskList => {
            let mask = v(0);
            let places: Vec<Handle> = if mask.is_finite() && mask >= 1.0 && mask.fract() == 0.0 {
                let bits = mask as u64;
                (0..64)
                    .filter(|b| bits >> b & 1 == 1)
                    .map(|b| engine.num(f64::from(b + 1)))
                    .collect()
            } else {
                Vec::new()
            };
            out[0] = engine.list(&places).to_value();
        }
        SymKind::ListAtMost { max, numbers } => {
            out[0] = match handle(v(0)) {
                Some(h) => {
                    let h = engine.list_at_most(h, max as usize);
                    let h = if numbers { engine.list_numbers(h) } else { h };
                    h.to_value()
                }
                None => v(0),
            }
        }
        SymKind::ChartData { datum } => {
            // Each entry's number, a number alone the one; none for the
            // missing value.
            let mut numbers = |x: f64| -> Vec<f64> {
                match handle(x) {
                    Some(h) => match engine.entries(h) {
                        Some(es) => es.into_iter().map(|e| engine.evaluate(e, None)).collect(),
                        None => vec![engine.evaluate(h, None)],
                    },
                    None if is_missing(x) => Vec::new(),
                    None => vec![x],
                }
            };
            let values = numbers(v(0));
            let list = match datum {
                ChartDatum::Outliers => chart_scale::outliers(&values),
                ChartDatum::BinEdges { right } | ChartDatum::BinCounts { right } => {
                    let bins = numbers(v(1));
                    let (edges, counts) = chart_scale::histogram(&values, &bins, right);
                    if matches!(datum, ChartDatum::BinEdges { .. }) {
                        edges
                    } else {
                        counts
                    }
                }
            };
            let hs: Vec<Handle> = list.into_iter().map(|x| engine.num(x)).collect();
            out[0] = engine.list(&hs).to_value();
        }
        SymKind::ChartBound { kind: how, .. } | SymKind::ChartSeriesSeen { kind: how, .. } => {
            let mut numbers = |x: f64| -> Vec<f64> {
                match handle(x) {
                    Some(h) => match engine.entries(h) {
                        Some(es) => es.into_iter().map(|e| engine.evaluate(e, None)).collect(),
                        None => vec![engine.evaluate(h, None)],
                    },
                    None if is_missing(x) => Vec::new(),
                    None => vec![x],
                }
            };
            let written =
                [v(0), v(1), v(2), v(3)].map(|x| if is_missing(x) { f64::NAN } else { x });
            let bins = numbers(v(4));
            // A series gives `x` where it writes one: none the missing
            // value.
            let series: Vec<chart_scale::Series> = (5..inputs.len())
                .step_by(2)
                .map(|i| chart_scale::Series {
                    values: numbers(v(i)),
                    x: (!is_missing(v(i + 1))).then(|| numbers(v(i + 1))),
                })
                .collect();
            out[0] = match kind {
                SymKind::ChartSeriesSeen { series: which, .. } => {
                    let seen = chart_scale::series_seen(how, &series, written, &bins);
                    let seen = seen.get(usize::from(which)).copied().unwrap_or(false);
                    f64::from(u8::from(seen))
                }
                SymKind::ChartBound { which, .. } => {
                    let bound =
                        chart_scale::bounds(how, &series, written, &bins)[usize::from(which)];
                    if bound.is_nan() { MISSING } else { bound }
                }
                _ => unreachable!(),
            };
        }
        SymKind::ListCount => {
            out[0] = match handle(v(0)) {
                Some(h) => engine.list_count(h) as f64,
                None if is_missing(v(0)) => 0.0,
                None => 1.0,
            }
        }
        SymKind::PiecewiseCases => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            out[0] = crate::sym::piecewise::cases(engine, vals[0], &vals[1..], false).to_value();
        }
        SymKind::PiecewiseDrawn => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            out[0] = crate::sym::piecewise::cases(engine, vals[0], &vals[1..], true).to_value();
        }
        SymKind::PiecewisePieces => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            out[0] = crate::sym::piecewise::pieces(engine, vals[0], &vals[1..]).to_value();
        }
        SymKind::PiecesIn => {
            let pieces = handle(v(0))
                .filter(|&h| crate::sym::piecewise::rows_of_pieces(engine.expr(h)).is_some());
            let name = |k| handle(v(k)).and_then(|h| engine.variable_name(h));
            out[0] = match (pieces, name(1), name(2)) {
                (Some(h), Some(from), Some(to)) => {
                    let to = engine.store(math_expressions::Expr::sym(&to));
                    engine
                        .over_pieces(h, &mut |engine, h| engine.substitute(h, &from, to))
                        .to_value()
                }
                _ => v(3),
            };
        }
        // The blank (a NaN math cell) has nothing to take out.
        SymKind::ExtractMath { what } => {
            out[0] = match handle(v(0)) {
                Some(h) => {
                    let part = crate::sym::extract::extract(engine.expr(h), what, v(1));
                    engine.store(part).to_value()
                }
                None => engine.blank().to_value(),
            };
        }
        SymKind::SimplifyAssuming { expand } => {
            out[0] = match handle(v(0)) {
                Some(h) => engine.simplify_assuming(h, handle(v(1)), expand).to_value(),
                // A number, which nothing assumed changes.
                None if v(0).is_finite() => v(0),
                None => engine.blank().to_value(),
            };
        }
        SymKind::Extrema { max, of } => {
            use crate::sym::extrema::Pieces;
            let mut vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            // A function of an interpolated or a piecewise one: its one
            // piece is that function's pieces, searched as they are.
            let mut of = of;
            let one = 1 + DOMAIN_CELLS;
            let mut scales = Vec::new();
            if of == Pieces::Nested {
                // A piece that is a piecewise function: its pieces, each
                // cut to that piece's domain (#5209), and to its own scale
                // where this one gives none (#5349).
                let mut flat = vals[..one].to_vec();
                for p in vals[one..].as_chunks::<{ PIECE_CELLS + 1 }>().0 {
                    let (piece, scale) = p.split_at(PIECE_CELLS);
                    if scale[0] < 0.0 {
                        let given = Some(-scale[0]).filter(|s| s.is_finite());
                        flat_pieces(engine, piece, given, &mut flat, &mut scales);
                    } else {
                        flat.extend_from_slice(piece);
                        scales.push(scale[0]);
                    }
                }
                vals = flat;
                of = Pieces::Piecewise;
            } else if of != Pieces::Numeric
                && vals.len() == one + PIECE_CELLS
                && let Some(h) = handle(vals[one])
                && let Some(pieces) = spline_pieces(engine, h, vals[one + 1])
            {
                vals.truncate(one);
                vals.extend(pieces);
                if of == Pieces::One {
                    of = Pieces::Spline;
                }
            }
            // A blank function (through two points at one x, #5193) has
            // no local extrema, and its global ones are blanks.
            let blank = vals.len() > one
                && vals[one..].chunks(PIECE_CELLS).all(|p| {
                    handle(p[0])
                        .is_none_or(|h| matches!(engine.expr(h), math_expressions::Expr::Blank))
                });
            if blank {
                use math_expressions::{Expr, expr::SeqKind};
                let e = Expr::Seq(
                    SeqKind::Tuple,
                    vec![
                        Expr::Seq(SeqKind::List, Vec::new()),
                        Expr::Blank,
                        Expr::Blank,
                    ],
                );
                out[0] = engine.store(e).to_value();
                return;
            }
            let found = crate::sym::extrema::search(engine, &vals[1..], vals[0], &scales, max, of);
            out[0] = engine.extrema_value(&found).to_value();
        }
        SymKind::Interpolate { n, .. } => {
            use crate::sym::interpolate::{Given, given_by, no_point};
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            let given: Vec<Given> = vals[3..]
                .as_chunks::<INTERPOLATE_POINT_CELLS>()
                .0
                .iter()
                .take(n as usize)
                .filter(|p| !no_point(p[0]))
                .map(|p| {
                    let (kind, has_x, has_y, has_slope) = given_by(p[0]);
                    let at = |v: f64, has: bool| has.then_some(v);
                    Given {
                        kind,
                        x: at(p[1], has_x),
                        y: at(p[2], has_y),
                        slope: at(p[3], has_slope),
                    }
                })
                .collect();
            match handle(vals[2]).and_then(|v| engine.variable_name(v)) {
                Some(var) => engine.interpolate(&given, vals[0], vals[1], &var, out),
                None => out.fill(f64::NAN),
            }
        }
        SymKind::MergeExtrema => {
            out[0] = match (handle(v(0)), handle(v(1))) {
                (Some(a), Some(b)) => engine.merge_extrema(a, b).to_value(),
                _ => f64::NAN,
            }
        }
        SymKind::Compare { opts } => {
            // A side with no expression (an empty input) is a blank where
            // blanks match (`matchBlanks`), as the current core reads one.
            let side = |engine: &mut Engine, x: f64| match handle(x) {
                None if opts.match_blanks && x.is_nan() => Some(engine.blank()),
                h => h,
            };
            // An allowed error read from a value (#5580): one that is no
            // number, or below 0, is read as not written, the default.
            let mut opts = opts;
            if opts.error_from_arg {
                let e = v(2);
                opts.allowed_error_bits = (e.is_finite() && e >= 0.0)
                    .then(|| crate::sym::error_bits(e))
                    .flatten();
                opts.error_from_arg = false;
            }
            out[0] = match (side(engine, v(0)), side(engine, v(1))) {
                (Some(a), Some(b)) => engine.compare(a, b, opts),
                _ => 0.0,
            }
        }
        SymKind::PeriodicSet { kinds } => {
            // A number input as an expression, a missing one blank.
            let mut math = |k: usize| {
                let x = v(k);
                if x.is_nan() {
                    engine.blank()
                } else if texts::kind_at(kinds, k) == texts::KIND_MATH {
                    Handle::from_value(x)
                } else {
                    engine.num(x)
                }
            };
            let (offsets, period) = (math(0), math(1));
            let (set, redundant) = engine.periodic_set(offsets, period, v(2), v(3));
            out[0] = set.to_value();
            out[1] = redundant;
            out[2] = engine.periodic_list(offsets, period, v(4), v(5)).to_value();
        }
        SymKind::MathOnBlank => {
            let blank = match handle(v(0)) {
                Some(h) => engine.is_wholly_blank(h),
                // Missing; or, for one reference to a math (input 2),
                // NaN, its cell's blank. A lowered math's NaN is not.
                None => is_missing(v(0)) || (v(2) == 1.0 && v(0).is_nan()),
            };
            // A fallback written as a number is held as one, as math.
            out[0] = match (blank, handle(v(1))) {
                (false, _) => v(0),
                (true, Some(_)) => v(1),
                (true, None) if is_missing(v(1)) => MISSING,
                (true, None) => engine.num(v(1)).to_value(),
            };
        }
        SymKind::IsBlank { matrix } => {
            out[0] = match handle(v(0)) {
                None => 1.0,
                Some(h) if engine.is_wholly_blank(h) => 1.0,
                Some(h) if matrix && engine.is_blank_matrix(h) => 1.0,
                Some(_) => 0.0,
            }
        }
        SymKind::SetRelation { rel, lists, opts } => {
            out[0] = match (handle(v(0)), handle(v(1))) {
                (Some(a), Some(b)) if engine.set_relation(a, b, rel, lists, opts) => 1.0,
                _ => 0.0,
            }
        }
        SymKind::ClampFunction | SymKind::WrapFunctionPeriodic => {
            out[0] = match handle(v(0)) {
                Some(h) if v(1).is_finite() && v(2).is_finite() => {
                    let (lo, hi) = (v(1), v(2));
                    let h = crate::sym::applied::solution(engine, h, handle(v(3)));
                    let h = if kind == SymKind::ClampFunction {
                        engine.over_pieces(h, &mut |engine, h| engine.clamp(h, lo, hi))
                    } else {
                        engine.over_pieces(h, &mut |engine, h| engine.wrap_periodic(h, lo, hi))
                    };
                    h.to_value()
                }
                _ => f64::NAN,
            }
        }
        SymKind::Grid => {
            let size = |x: f64| {
                if x.is_finite() && x >= 0.0 {
                    x as u32
                } else {
                    0
                }
            };
            let entries: Vec<f64> = inputs[2..].iter().map(|c| cells[c.index()]).collect();
            out[0] = engine.grid(size(v(0)), size(v(1)), &entries).to_value();
        }
        SymKind::MatrixSize { cols, remembers } => {
            let (r, c) = handle(v(0)).map_or((1, 1), |h| match remembers {
                // A matrix input's own value.
                true => engine.matrix_size(h),
                false => engine.columned_size(h),
            });
            out[0] = f64::from(if cols { c } else { r });
        }
        SymKind::RowAnchor => {
            let k = v(1);
            let k = if k.is_finite() && k >= 1.0 {
                k as usize
            } else {
                0
            };
            let (x, y) = engine.row_anchor(handle(v(0)), k);
            out[0] = x;
            out[1] = y;
        }
        // The blank (a NaN math cell) has blank parts.
        SymKind::FractionPart { den } => {
            out[0] = handle(v(0)).map_or(f64::NAN, |h| engine.fraction_part(h, den).to_value());
        }
        SymKind::FractionOf => {
            out[0] = engine
                .fraction_of_parts(handle(v(0)), handle(v(1)))
                .to_value();
        }
        SymKind::SampleTape { .. } => unreachable!("tapes run in step_sym"),
        SymKind::StyleText { .. } => unreachable!("style texts run in step_sym"),
        // math-operators group
        SymKind::SolveEquations => {
            let var = handle(v(1))
                .and_then(|h| engine.symbols(h))
                .and_then(|names| names.into_iter().next());
            let solutions = match (handle(v(0)), var) {
                (Some(h), Some(var)) => {
                    crate::sym::solve::solutions(engine.expr(h), &var, [v(2), v(3)], v(4))
                }
                _ => math_expressions::Expr::Seq(math_expressions::expr::SeqKind::List, vec![]),
            };
            out[0] = engine.store(solutions).to_value();
        }
        // The blank stays the blank.
        SymKind::Normalize { post } => {
            out[0] = match handle(v(0)) {
                Some(h) => post.apply(engine, h).to_value(),
                None => v(0),
            };
        }
        SymKind::Substitute { post } => {
            // A blank replacement, an empty input's, takes the match's
            // place as one written does (VALUES-2.3).
            let with = handle(v(2)).or_else(|| handle(v(1)).map(|_| engine.math_of_text("")));
            out[0] = match (handle(v(0)), handle(v(1)), with) {
                (Some(h), Some(m), Some(r)) => {
                    let h = crate::sym::math_ops::substitute(engine, h, m, r);
                    post.apply(engine, h).to_value()
                }
                _ => v(0),
            };
        }
        SymKind::EntriesList => {
            out[0] = match shaped(engine, cells, inputs) {
                Some(h) => crate::sym::math_ops::entries_list(engine, h).to_value(),
                None => v(0),
            };
        }
        SymKind::EntriesVector => {
            out[0] = match shaped(engine, cells, inputs) {
                Some(h) => crate::sym::math_ops::entries_vector(engine, h).to_value(),
                None => v(0),
            };
        }
        SymKind::AsMatrix => {
            out[0] = match shaped(engine, cells, inputs) {
                Some(h) => engine.as_matrix(h).to_value(),
                None => v(0),
            };
        }
        SymKind::MatrixLines { cols, matrices } => {
            out[0] = match shaped(engine, cells, inputs) {
                Some(h) => engine.matrix_lines(h, cols, matrices).to_value(),
                None => v(0),
            };
        }
        SymKind::MatrixFit {
            by,
            rows,
            cols,
            lines,
            width,
            sized,
        } => {
            use crate::sym::engine::MatrixFit;
            let n = OpSpec::Sym(kind).arity();
            let asked = sized.then(|| (v(n - 2), v(n - 1)));
            let fit = MatrixFit::of(engine, by, (rows, cols), asked, (lines, width), &v);
            out[0] = engine.fitted_matrix(&fit, &v).to_value();
        }
        SymKind::MatrixSizeList => {
            let (r, c) = handle(v(0)).map_or((1, 1), |h| engine.columned_size(h));
            out[0] = engine.matrix_size_list(r, c).to_value();
        }
        SymKind::EmptyIfMissing { text: false } => {
            out[0] = match handle(v(0)) {
                Some(_) => v(0),
                None => engine.empty_list().to_value(),
            };
        }
        SymKind::ListAmong { bracket } => {
            out[0] = engine.list_among(handle(v(0)), bracket);
        }
        SymKind::SetToList => {
            out[0] = match handle(v(0)) {
                Some(h) => crate::sym::math_ops::set_to_list(engine, h).to_value(),
                None => v(0),
            };
        }
        SymKind::Eigen => {
            let e = match handle(v(0)) {
                Some(h) => crate::sym::eigen::decomposition(engine.expr(h)),
                None => crate::sym::eigen::decomposition(&math_expressions::Expr::Blank),
            };
            out[0] = engine.store(e).to_value();
        }
        SymKind::MatchPattern => {
            let on = |k: usize| v(k) == 1.0;
            let opts = crate::sym::PatternOpts {
                implicit_identities: on(4),
                permutations: on(5),
                numeric: on(6),
                variables: on(7),
                with_blanks: on(8),
            };
            let found = match handle(v(0)) {
                Some(h) => {
                    let at = |k: usize| handle(v(k)).map(|p| engine.expr(p));
                    crate::sym::pattern::matches(engine.expr(h), at(1), at(2), at(3), opts)
                }
                None => None,
            };
            let matched = found.is_some();
            let list = math_expressions::Expr::Seq(
                math_expressions::expr::SeqKind::List,
                found.unwrap_or_default(),
            );
            out[0] = engine.store(list).to_value();
            out[1] = if matched { 1.0 } else { 0.0 };
        }
        SymKind::SameFactoring { mut opts } => {
            if opts.flags_from_args {
                let on = |i: usize| v(i) != 0.0 && !v(i).is_nan();
                opts.restrict_division = on(3);
                opts.monomial_must_match = on(4);
                opts.only_sign_differences = on(5);
            }
            let var = handle(v(2))
                .and_then(|h| engine.symbols(h))
                .and_then(|names| names.into_iter().next())
                .unwrap_or_else(|| "x".into());
            out[0] = match (handle(v(0)), handle(v(1))) {
                (Some(a), Some(b))
                    if crate::sym::factoring::same_factoring(
                        engine.expr(a),
                        engine.expr(b),
                        &var,
                        opts,
                    ) =>
                {
                    1.0
                }
                _ => 0.0,
            };
        }
        SymKind::OdeSolution { n, k, kinds } => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            let inputs = crate::sym::ode::Inputs {
                n: n as usize,
                kinds,
                vals: &vals,
            };
            out[0] = inputs.solution(engine, k as usize);
        }
        SymKind::OdeLatex { .. } | SymKind::TextLength | SymKind::HasLatex => {
            unreachable!("text runs in step_sym")
        }
        SymKind::Join { .. }
        | SymKind::JoinWith { .. }
        | SymKind::Order { .. }
        | SymKind::Tally { .. }
        | SymKind::TallyDistinct { .. }
        | SymKind::TextFind { .. }
        | SymKind::TextEquals { .. }
        | SymKind::EmptyIfMissing { text: true }
        | SymKind::TextListEquals { .. }
        | SymKind::TextChoice { .. }
        | SymKind::TextPlace { .. }
        | SymKind::PlaceText { .. }
        | SymKind::TextsRanked { .. }
        | SymKind::TextItemsNamed { .. }
        | SymKind::SheetEvaluated
        | SymKind::SizeText { .. }
        | SymKind::TableSetting(_)
        | SymKind::PanelLayout { .. }
        | SymKind::ParseLength
        | SymKind::TextOnBlank
        | SymKind::TextNumber
        | SymKind::TextAsNumber { .. }
        | SymKind::TextAsMath
        | SymKind::TextAsMathIn(_)
        | SymKind::BooleanWord { .. }
        | SymKind::DirectionWord
        | SymKind::DirectionCode
        | SymKind::SubstitutePostOf { .. }
        | SymKind::NormalizeBy { .. }
        | SymKind::TextListAsMath
        | SymKind::ShownTextAsMath
        | SymKind::EntryAsMath { .. }
        | SymKind::LatexAsMath
        | SymKind::NotationText { .. }
        | SymKind::DelimitedLatex
        | SymKind::QuotedText { .. }
        | SymKind::DelimitedText
        | SymKind::Letters
        | SymKind::LetterNumber
        | SymKind::LettersLowercase
        | SymKind::MathOperator
        | SymKind::Lorem
        | SymKind::EmptyText
        | SymKind::Chem { .. }
        | SymKind::SubstituteText
        | SymKind::SplitCount { .. }
        | SymKind::SplitPiece
        | SymKind::GroupedText
        | SymKind::SplitJoined
        | SymKind::Pluralized { .. }
        | SymKind::TextListJoin { .. }
        | SymKind::MathText { .. } => {
            unreachable!("text runs in step_sym")
        }
        SymKind::SampleQuadratic => {
            let (a, b, c, lo, hi) = (v(0), v(1), v(2), v(3), v(4));
            if lo.is_finite() && hi.is_finite() {
                for (i, o) in out.iter_mut().enumerate() {
                    let x = sample_at(lo, hi, i);
                    *o = (a * x + b) * x + c;
                }
            } else {
                out.fill(f64::NAN);
            }
        }
        SymKind::Applied => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            let formula = handle(vals[0]).filter(|_| vals[1] == 1.0);
            out[0] = match (formula, handle(vals[2])) {
                (_, Some(input)) => {
                    crate::sym::applied::apply(engine, &vals[3..], input, formula).to_value()
                }
                (Some(h), None) => h.to_value(),
                (None, None) => f64::NAN,
            };
        }
        SymKind::Within { .. } => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            out[0] = handle(vals[0]).map_or(vals[0], |h| {
                crate::sym::applied::within(engine, h, vals[1], &vals[2..]).to_value()
            });
        }
        SymKind::Unapplied => {
            out[0] =
                handle(v(0)).map_or(v(0), |h| crate::sym::applied::shown(engine, h).to_value());
        }
        SymKind::EvalFunction => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            // At a blank a numeric function is one (VALUES-2.3).
            if is_blank_number(vals[0]) {
                out.fill(MISSING);
            } else {
                eval_function(engine, &vals[1..], &[vals[0]], out);
            }
        }
        SymKind::EvalIterate => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            let (x, f) = (vals[0], &vals[1..]);
            // After a blank, or at a number where it isn't defined, a blank;
            // after a NaN or a symbol, no number.
            if is_blank_number(x) || !x.is_nan() && !defined_at(engine, f, x) {
                out.fill(MISSING);
            } else {
                eval_function(engine, f, &[x], out);
            }
        }
        SymKind::NearestAlong { flipped } => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            out[0] = nearest_along(engine, &vals, flipped);
        }
        SymKind::OnFunction { flipped } => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            let at = |engine: &mut Engine, along: f64| {
                let mut across = [f64::NAN];
                eval_function(engine, &vals[6..], &[along], &mut across);
                across[0]
            };
            let (along, across) = (usize::from(flipped), usize::from(!flipped));
            let mut t = vector::into_domain(vals[along], &vals[6..6 + DOMAIN_CELLS]);
            let mut y = at(engine, t);
            // With no number asked it is over none, and near none.
            if !y.is_finite() && vals[along].is_finite() && vals[across].is_finite() {
                let near = nearest_along(engine, &vals, flipped);
                let there = at(engine, near);
                (t, y) = if there.is_finite() {
                    (near, there)
                } else {
                    (vals[along], vals[across])
                };
            }
            out[along] = t;
            out[across] = y;
        }
        SymKind::NearestOnSpline { uniform } => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            let f = &vals[6..];
            let [x, y] = nearest_by(&vals[..6], |ts, xs, ys| {
                bezier_at(f, 0, uniform, true, ts, xs);
                bezier_at(f, 1, uniform, true, ts, ys);
            });
            out[0] = x;
            out[1] = y;
        }
        SymKind::NearestOnCurve => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            let [x, y] = nearest_on_curve(engine, &vals);
            out[0] = x;
            out[1] = y;
        }
        SymKind::PackLists { lists, cap, .. } => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            let (of_lists, numbers) = vals.split_at(2 * lists as usize);
            out.fill(MISSING);
            if of_lists.iter().all(|v| v.is_finite()) {
                let past = |i: usize| {
                    of_lists.as_chunks::<2>().0.iter().any(|&[at, live]| {
                        let at = at as usize;
                        (at..at + usize::from(cap)).contains(&i) && i - at >= live as usize
                    })
                };
                let kept = (0..numbers.len()).filter(|&i| !past(i));
                for (o, i) in out.iter_mut().zip(kept) {
                    *o = numbers[i];
                }
            }
        }
        SymKind::SampleFunction => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            let (lo, hi) = (vals[0], vals[1]);
            if lo.is_finite() && hi.is_finite() {
                let xs: Vec<f64> = (0..SAMPLES).map(|i| sample_at(lo, hi, i)).collect();
                eval_function(engine, &vals[2..], &xs, out);
            } else {
                out.fill(f64::NAN);
            }
        }
        SymKind::BezierPoints { kind, uniform } => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            let found = bezier_points(&vals, kind, uniform);
            out[0] = engine.points_value(&found).to_value();
        }
        SymKind::SampleBezier {
            coord,
            uniform,
            ends,
        } => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            sample_bezier(&vals, coord as usize, uniform, ends, out);
        }
        SymKind::BezierEnds { forward, uniform } => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            let (spline, tail) = vals.split_at(vals.len() - 6);
            let on = extrapolates(tail[usize::from(forward)]);
            let coeffs = if on {
                bezier_coeffs(spline, uniform)
            } else {
                Vec::new()
            };
            out[0] = match bezier_extrapolation(&coeffs, forward, &tail[2..]) {
                Some((mode, _)) if on => f64::from(mode) + 1.0,
                _ => 1.0,
            };
        }
        SymKind::SubstituteFunction { lists, .. } => {
            let mut vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            // A list with no items is missing, and gives no input.
            for (k, v) in vals.iter_mut().skip(10).take(64).enumerate() {
                if lists >> k & 1 == 1 && is_missing(*v) {
                    *v = engine.empty_list().to_value();
                }
            }
            out[0] = substitute_function(engine, &vals).to_value();
        }
        SymKind::IterateFunction { n } => {
            let mut vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            let entry = |engine: &mut Engine, of: Option<Handle>, k: usize| {
                of.and_then(|h| engine.entry(h, k as f64))
            };
            let before = vals.pop().and_then(handle);
            // How many entries a value is an iterate of.
            let size = |engine: &mut Engine, h: Handle| {
                let h = engine.as_tuple(h);
                engine.is_coordinates(h).then(|| engine.count(h))
            };
            let inputs = handle(vals[8])
                .and_then(|h| engine.symbols(h))
                .map(|names| names.len());
            let held = before.and_then(|h| size(engine, h));
            let agree = before == Some(too_long())
                || held.is_some() && held == inputs && (n == 0 || held == Some(n as usize));
            if !agree {
                out.fill(MISSING);
                return;
            }
            match held {
                Some(1) if n == 0 => vals.push(before.map_or(MISSING, Handle::to_value)),
                _ => {
                    let many = held.filter(|_| n == 0).unwrap_or(n as usize);
                    for k in 1..=many {
                        vals.push(entry(engine, before, k).map_or(MISSING, Handle::to_value));
                    }
                }
            }
            let next = substitute_function(engine, &vals);
            // Read as numbers, one outside the domain is NaN and no tuple:
            // every entry is a blank (VALUES-1.2).
            let outside = n > 0
                && vals[0] == 0.0
                && engine.entry(next, 2.0).is_none()
                && engine.evaluate(next, None).is_nan();
            if !outside
                && next != too_long()
                && !engine.is_blank(next)
                && size(engine, next) != held
            {
                out.fill(MISSING);
                return;
            }
            if n == 0 {
                out[0] = next.to_value();
                return;
            }
            let next = (!outside).then_some(next);
            let blank = engine.blank();
            let entries: Vec<Handle> = (1..=n as usize)
                .map(|k| {
                    let h = entry(engine, next, k);
                    out[k] = h.map_or(MISSING, Handle::to_value);
                    h.unwrap_or(blank)
                })
                .collect();
            // Of one too long, each entry is, and it is that too.
            out[0] = if entries.iter().all(|&h| h == too_long()) {
                too_long()
            } else {
                engine.tuple(&entries)
            }
            .to_value();
        }
        SymKind::IntervalEnds { .. } => {
            let maths: Vec<Option<Handle>> =
                inputs.iter().map(|c| handle(cells[c.index()])).collect();
            engine.interval_ends(&maths, out);
        }
        SymKind::LineCoeffs => {
            let var = |k| handle(v(k)).and_then(|h| engine.symbol(h));
            let coeffs = match (handle(v(0)), var(1), var(2)) {
                (Some(h), Some(vx), Some(vy)) => engine.line_coeffs(h, &vx, &vy),
                _ => None,
            };
            // No line: blanks, as the current core's.
            out[..3].copy_from_slice(&coeffs.unwrap_or([MISSING; 3]));
        }
        SymKind::FitPoints => {
            let coords = handle(v(0)).map_or_else(Vec::new, |h| engine.point_list(h));
            let [m, k] = vector::best_fit_line(&coords);
            out[..3].copy_from_slice(&if m.is_nan() {
                [MISSING; 3]
            } else {
                [m, -1.0, k]
            });
        }
        SymKind::Pack { .. } => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            out[0] = engine.pack(&vals).to_value();
        }
        SymKind::Column { k } => {
            out[0] = match handle(v(0)) {
                Some(h) => crate::sym::math_ops::column(engine, h, k as usize).to_value(),
                None => v(0),
            };
        }
        SymKind::Domains { .. } => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            out[0] = engine.domains(&vals).to_value();
        }
        SymKind::Tuple { kinds, .. }
        | SymKind::ListOf { kinds, .. }
        | SymKind::ListJoin { kinds, .. }
        | SymKind::Bracketed { kinds, .. } => {
            let kinds = engine.kinds(kinds, inputs.len());
            let hs: Vec<Handle> = inputs
                .iter()
                .enumerate()
                .map(|(i, c)| entry_math(engine, cells[c.index()], kinds.at(i) == texts::KIND_MATH))
                .collect();
            // An iterate's entries, of one too long: it is that too.
            if matches!(kind, SymKind::Tuple { .. })
                && !hs.is_empty()
                && hs.iter().all(|&h| h == too_long())
            {
                out[0] = too_long().to_value();
                return;
            }
            out[0] = match kind {
                SymKind::ListOf { .. } => engine.list(&hs),
                // A list input's binding keeps a blank as one entry, as a
                // list of its entries does (#4106).
                SymKind::ListJoin {
                    lists,
                    writes: true,
                    ..
                } => {
                    let blanks = hs
                        .iter()
                        .enumerate()
                        .filter(|&(k, &h)| k < 64 && engine.is_blank(h))
                        .fold(0u64, |m, (k, _)| m | 1 << k);
                    engine.joined_list(&hs, lists & !blanks)
                }
                SymKind::ListJoin { lists, .. } => engine.joined_list(&hs, lists),
                SymKind::Bracketed {
                    lists, brackets, ..
                } => engine.bracketed(&hs, lists, brackets.shape()),
                // A point that is one math, no point, is that math (#4070).
                _ if inputs.len() > 1 && is_whole(v(0), v(1)) => hs[0],
                _ => engine.tuple(&hs),
            }
            .to_value();
        }
        SymKind::LiveList {
            n,
            width,
            bracket,
            kinds,
        } => {
            let kinds = engine.kinds(kinds, inputs.len());
            let live = cells[inputs[0].index()];
            let m = if live.fract() == 0.0 && live >= 0.0 {
                (live as usize).min(n as usize)
            } else {
                0
            };
            let w = usize::from(width.max(1));
            let mut entries: Vec<Handle> = Vec::with_capacity(m);
            for k in 0..m {
                let mut hs: Vec<Handle> = Vec::with_capacity(w);
                for j in 0..w {
                    let i = 1 + k * w + j;
                    let x = cells[inputs[i].index()];
                    hs.push(entry_math(engine, x, kinds.at(i) == texts::KIND_MATH));
                }
                entries.push(if w == 1 { hs[0] } else { engine.tuple(&hs) });
            }
            out[0] = match entries[..] {
                // A list input's binding: a list, of however many, an entry
                // that is a list its items.
                _ if bracket == Bracketed::LIST => {
                    let mut items = Vec::with_capacity(entries.len());
                    for h in entries {
                        if engine.is_list(h.to_value()) {
                            let n = engine.list_count(h);
                            items.extend((1..=n).filter_map(|k| engine.entry(h, k as f64)));
                        } else {
                            items.push(h);
                        }
                    }
                    engine.list(&items).to_value()
                }
                [] if bracket != Bracketed::Entry => MISSING,
                // One blank entry is a list of it: the blank alone is a list
                // of none to what counts or joins its items.
                [one] if bracket != Bracketed::Entry && engine.is_wholly_blank(one) => {
                    engine.list(&[one]).to_value()
                }
                [one] if bracket != Bracketed::Entry => one.to_value(),
                _ => {
                    let bracket = match bracket {
                        Bracketed::Angled => {
                            Bracketed::Alone(match inputs.last().map(|c| cells[c.index()]) {
                                Some(1.0) => crate::sym::Shape::AltVector,
                                _ => crate::sym::Shape::Tuple,
                            })
                        }
                        other => other,
                    };
                    let list = engine.list(&entries);
                    engine.list_among(Some(list), bracket)
                }
            };
        }
        SymKind::ListOfMath | SymKind::ListOfShown | SymKind::ListOfProducts { .. } => {
            let gated = usize::from(kind == SymKind::ListOfShown);
            let hs: Vec<Handle> = inputs
                .chunks(2 + gated)
                .filter(|entry| gated == 0 || cells[entry[0].index()] > 0.0)
                .map(|entry| {
                    let pair = &entry[gated..];
                    let expr = cells[pair[0].index()];
                    let value = pair.get(1).map_or(f64::NAN, |c| cells[c.index()]);
                    match handle(expr) {
                        // One the engine holds; a cell that holds no
                        // expression is the blank, never read as one.
                        Some(h) if h.index() < engine.end() => h,
                        Some(_) => engine.blank(),
                        None if !value.is_nan() => engine.num(value),
                        None => engine.blank(),
                    }
                })
                .collect();
            out[0] = match kind {
                // Each `per` values one entry, their product (ADR 0136).
                SymKind::ListOfProducts { per } if per > 0 => {
                    let products: Vec<Handle> = hs
                        .chunks(usize::from(per))
                        .map(|chunk| {
                            let l = engine.list(chunk);
                            engine.reduce_entries(l, crate::program::Reduction::Product, false)
                        })
                        .collect();
                    engine.list(&products).to_value()
                }
                _ => engine.list(&hs).to_value(),
            };
        }
        SymKind::DerivativeBy => {
            // A subscripted variable (`x_2`) by its flat name.
            let var = handle(v(1)).and_then(|h| engine.variable_name(h));
            out[0] = match (handle(v(0)), var) {
                // A function with no formula has no derivative.
                (Some(h), Some(_)) if engine.is_the_blank(h) => f64::NAN,
                (Some(h), Some(var)) => engine
                    .over_pieces(h, &mut |engine, h| engine.derivative(h, &var))
                    .to_value(),
                _ => f64::NAN,
            }
        }
        SymKind::Sample => {
            let (lo, hi) = (v(1), v(2));
            match handle(v(0)) {
                Some(h) if lo.is_finite() && hi.is_finite() => {
                    let xs: Vec<f64> = (0..SAMPLES).map(|i| sample_at(lo, hi, i)).collect();
                    engine.evaluate_many(h, "x", &xs, out);
                }
                _ => out.fill(f64::NAN),
            }
        }
    }
}

/// One text-reading operation (ADR 0053): a join, which interns the text
/// it makes, or an order, which only reads. Without the document's strings
/// a join makes no string (NaN) and an order reads every string as empty.
fn run_text(
    engine: &mut Engine,
    mut texts: Option<&mut Texts>,
    kind: SymKind,
    cells: &[f64],
    inputs: &[CellIdx],
    out: &mut [f64],
) {
    use crate::document::table::{BLANK, format_number};
    use texts::{KIND_MATH, KIND_TEXT};
    let v = |k: usize| cells[inputs[k].index()];
    match kind {
        SymKind::Join { .. } | SymKind::JoinWith { .. } => {
            let (n, kinds, booleans, sep) = match kind {
                SymKind::Join {
                    n, kinds, booleans, ..
                } => (n, kinds, booleans, ", "),
                SymKind::JoinWith { n, kinds, sep } => {
                    let booleans = matches!(sep, texts::Sep::Live { booleans: true });
                    (n, kinds, booleans, sep.as_str())
                }
                _ => unreachable!(),
            };
            if n == 0 {
                out[0] = MISSING;
                return;
            }
            // `Sep::Words` leaves out an empty text, or none (#2993).
            let words = matches!(
                kind,
                SymKind::JoinWith {
                    sep: texts::Sep::Words
                        | texts::Sep::Commas
                        | texts::Sep::Entries
                        | texts::Sep::Rows,
                    ..
                }
            );
            let mut joined = String::new();
            // The items of a repeat or a listing group, texts all, as the
            // document writes them.
            if let SymKind::JoinWith {
                sep: by @ (texts::Sep::Items | texts::Sep::Run | texts::Sep::Listed),
                ..
            } = kind
            {
                let held = texts.as_deref();
                let parts: Vec<&str> = (0..n as usize)
                    .map(|i| held.and_then(|t| t.get(v(i))).unwrap_or(""))
                    .collect();
                match by {
                    texts::Sep::Listed => texts::join_listed(&parts, &mut joined),
                    _ => texts::join_items(parts.iter().copied(), sep, &mut joined),
                }
                out[0] = match texts.as_deref_mut() {
                    Some(t) => t.intern(&joined),
                    None => f64::NAN,
                };
                return;
            }
            let kinds = engine.kinds(kinds, inputs.len());
            let count = match kind {
                SymKind::JoinWith {
                    sep: texts::Sep::Live { .. },
                    ..
                } => (v(n as usize - 1) as usize).min(n as usize - 1),
                _ => n as usize,
            };
            for i in 0..count {
                let x = v(i);
                if words {
                    let empty = x.is_nan() && !is_missing(x) && symbolic_handle(x).is_none()
                        || kinds.at(i) == KIND_TEXT
                            && texts
                                .as_deref()
                                .and_then(|t| t.get(x))
                                .is_none_or(str::is_empty);
                    if empty {
                        continue;
                    }
                    if !joined.is_empty() {
                        joined.push_str(sep);
                    }
                } else if i > 0 {
                    joined.push_str(sep);
                }
                if is_missing(x) {
                    joined.push_str(BLANK);
                    continue;
                }
                match kinds.at(i) {
                    KIND_TEXT => {
                        joined.push_str(texts.as_deref().and_then(|t| t.get(x)).unwrap_or(""))
                    }
                    // A coordinate that is no number is its math (ADR 0139).
                    _ if let Some(h) = symbolic_handle(x) => {
                        joined.push_str(&crate::sym::display::super_subscripts_to_unicode(
                            &engine.text(Handle::new(h)),
                        ))
                    }
                    KIND_MATH if x.is_nan() => joined.push_str(BLANK),
                    // Its numbers' subscripts and superscripts in Unicode
                    // (`x²`, `x₁`), as the current core writes a math in a
                    // text.
                    KIND_MATH => {
                        joined.push_str(&crate::sym::display::super_subscripts_to_unicode(
                            &engine.text(Handle::from_value(x)),
                        ))
                    }
                    _ if booleans => joined.push_str(if x != 0.0 && !x.is_nan() {
                        "true"
                    } else {
                        "false"
                    }),
                    _ => joined.push_str(&format_number(x)),
                }
            }
            if let SymKind::JoinWith {
                sep: texts::Sep::Spaced,
                ..
            } = kind
                && let Some(spaced) = crate::components::values::text::one_space_each(&joined)
            {
                joined = spaced;
            }
            // A text of entries joined as words: a space between each two.
            if let SymKind::JoinWith {
                sep: texts::Sep::Words,
                ..
            } = kind
                && joined.contains(texts::Sep::Entries.as_str())
            {
                joined = joined.replace(texts::Sep::Entries.as_str(), sep);
            }
            out[0] = match texts.as_deref_mut() {
                Some(t) => t.intern(&joined),
                None => f64::NAN,
            };
        }
        SymKind::Order { n, kinds } => {
            let kinds = engine.kinds(kinds, inputs.len());
            let n = n as usize;
            let mut order: Vec<usize> = (0..n).collect();
            let t = texts.as_deref();
            // Blanks go after every value, in the order written (LISTS-2.5).
            let blank: Vec<bool> = (0..n)
                .map(|i| {
                    is_missing(v(i))
                        || kinds.at(i) == KIND_MATH
                            && handle(v(i)).is_none_or(|h| engine.is_blank(h))
                })
                .collect();
            if (0..n).any(|i| kinds.at(i) == KIND_TEXT) {
                // A text among them: every one by its text.
                let words: Vec<String> = (0..n)
                    .map(|i| texts::compare_text(engine, t, kinds.at(i), v(i)))
                    .collect();
                order.order_by(|&a, &b| {
                    if blank[a] || blank[b] {
                        blank[a].cmp(&blank[b])
                    } else {
                        words[a].cmp(&words[b])
                    }
                });
            } else {
                // Numbers and maths (LISTS-2.5): those with a numerical
                // value first, by value, a NaN number after them; those
                // without, after all of them, by their text.
                let value: Vec<Option<f64>> = (0..n)
                    .map(|i| match kinds.at(i) {
                        KIND_MATH => {
                            let x = handle(v(i)).map_or(f64::NAN, |h| engine.evaluate(h, None));
                            (!x.is_nan()).then_some(x)
                        }
                        _ => Some(v(i)),
                    })
                    .collect();
                let words: Vec<Option<String>> = (0..n)
                    .map(|i| {
                        value[i]
                            .is_none()
                            .then(|| texts::compare_text(engine, t, kinds.at(i), v(i)))
                    })
                    .collect();
                let compare = |a: usize, b: usize| match (value[a], value[b]) {
                    (Some(a), Some(b)) => a
                        .is_nan()
                        .cmp(&b.is_nan())
                        .then(a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => words[a].cmp(&words[b]),
                };
                order.order_by(|&a, &b| {
                    if blank[a] || blank[b] {
                        blank[a].cmp(&blank[b])
                    } else {
                        compare(a, b)
                    }
                });
            }
            for (o, k) in out.iter_mut().zip(order) {
                *o = (k + 1) as f64;
            }
        }
        SymKind::Tally { n, k, kinds } => {
            let kinds = engine.kinds(kinds, inputs.len());
            let (n, k) = (n as usize, k as usize);
            let t = texts.as_deref();
            let as_text = (0..n + k).any(|i| kinds.at(i) == KIND_TEXT);
            let keys: Vec<Option<texts::TallyKey>> = (0..n + k)
                .map(|i| texts::tally_key(&mut *engine, t, kinds.at(i), v(i), as_text))
                .collect();
            let (values, categories) = keys.split_at(n);
            for (o, c) in out.iter_mut().zip(categories) {
                *o = match c {
                    None => 0.0,
                    Some(c) => values.iter().flatten().filter(|x| x.equals(c)).count() as f64,
                };
            }
        }
        SymKind::TallyDistinct { n, kinds } => {
            let kinds = engine.kinds(kinds, inputs.len());
            let n = n as usize;
            let t = texts.as_deref();
            let as_text = (0..n).any(|i| kinds.at(i) == KIND_TEXT);
            let keys: Vec<Option<texts::TallyKey>> = (0..n)
                .map(|i| texts::tally_key(&mut *engine, t, kinds.at(i), v(i), as_text))
                .collect();
            texts::tally_distinct(&keys, out);
        }
        SymKind::TextFind { n, kinds, find } => {
            let kinds = engine.kinds(kinds, inputs.len());
            let t = texts.as_deref();
            let n = n as usize;
            // A text among them: every one by its text. Else numbers and
            // maths as a sort orders them (LISTS-2.5): by value, those
            // with none after them by text (#4535).
            let as_text = (0..n).any(|i| kinds.at(i) == KIND_TEXT);
            // A math holding a list (a list input's) is its items, each a
            // place of its own; the target is one value.
            let first = usize::from(matches!(find, TextFind::Equal | TextFind::Place { .. }));
            let mut among: Vec<(f64, u128)> = Vec::with_capacity(n);
            for i in 0..n {
                let (x, kind) = (v(i), kinds.at(i));
                match handle(x).filter(|_| i >= first && kind == KIND_MATH) {
                    Some(h) if engine.is_list(x) => {
                        for k in 1..=engine.list_count(h) {
                            let item = engine.list_item(h, k as f64);
                            among.push((item.map_or(MISSING, Handle::to_value), kind));
                        }
                    }
                    _ => among.push((x, kind)),
                }
            }
            let words: Vec<Option<texts::FindKey>> = among
                .into_iter()
                .map(|(x, kind)| {
                    // No value, and a blank, take no part (LISTS-2.5).
                    // NaN is a value, ordered by its text (#4624), that
                    // equals nothing, another NaN included (#4342).
                    if is_missing(x)
                        || (x.is_nan()
                            && (kind != texts::KIND_NUMBER || find == TextFind::Equal && !as_text))
                        || (kind == KIND_MATH && handle(x).is_some_and(|h| engine.is_blank(h)))
                        || (find == TextFind::Equal
                            && !as_text
                            && kind == KIND_MATH
                            && handle(x).is_some_and(|h| engine.is_nan_number(h)))
                    {
                        return None;
                    }
                    let value = match kind {
                        _ if as_text => None,
                        KIND_MATH => Some(handle(x).map_or(f64::NAN, |h| engine.evaluate(h, None)))
                            .filter(|y| !y.is_nan()),
                        _ => Some(x).filter(|y| !y.is_nan()),
                    };
                    Some(match value {
                        Some(y) => texts::FindKey::Value(y),
                        None => texts::FindKey::Word(texts::compare_text(engine, t, kind, x)),
                    })
                })
                .collect();
            out[0] = find.position(&words);
        }
        SymKind::TextEquals {
            case_insensitive,
            matching,
            blanks,
        } => {
            let t = texts.as_deref();
            if matching != TextMatch::Answer {
                // No text matches a missing or NaN one, as no id did.
                let [a, b] = [0, 1].map(|i| {
                    let x = v(i);
                    (!x.is_nan()).then(|| t.and_then(|t| t.get(x)).unwrap_or(""))
                });
                out[0] = match (a, b) {
                    (Some(a), Some(b))
                        if (blanks || !a.contains(BLANK))
                            && texts::condition_match(a, b, case_insensitive, matching) =>
                    {
                        1.0
                    }
                    _ => 0.0,
                };
                return;
            }
            let [a, b] = [0, 1].map(|i| {
                let x = v(i);
                let text = if is_missing(x) {
                    ""
                } else {
                    t.and_then(|t| t.get(x)).unwrap_or("")
                };
                texts::answer_text(text, case_insensitive)
            });
            out[0] = if a == b { 1.0 } else { 0.0 };
        }
        SymKind::TextListEquals {
            typed: given,
            n,
            case_insensitive,
            partial,
            unordered,
            exact,
            live,
        } => {
            let t = texts.as_deref();
            // An entry past a live side's end is none.
            let entry = |side: u8, i: usize| live & (1 << side) == 0 || !v(i).is_nan();
            let text_of = |x: f64| {
                if is_missing(x) || x.is_nan() {
                    ""
                } else {
                    t.and_then(|t| t.get(x)).unwrap_or("")
                }
            };
            let typed: Vec<String> = if given == 0 {
                text_ops::list_items(text_of(v(0)))
                    .iter()
                    .map(|e| texts::answer_text(e, case_insensitive))
                    .collect()
            } else {
                (0..given as usize)
                    .filter(|&i| entry(0, i))
                    .map(|i| texts::answer_text(text_of(v(i)), case_insensitive))
                    .collect()
            };
            let at = given.max(1) as usize;
            let wanted: Vec<String> = (at..at + n as usize)
                .filter(|&i| entry(1, i))
                .map(|i| texts::answer_text(text_of(v(i)), case_insensitive))
                .collect();
            out[0] = texts::list_match(&typed, &wanted, partial, unordered && !exact, exact);
        }
        SymKind::TextChoice { n } => {
            let t = texts.as_deref();
            let text_of = |x: f64| {
                if is_missing(x) {
                    ""
                } else {
                    t.and_then(|t| t.get(x)).unwrap_or("")
                }
            };
            let written = text_of(v(0)).trim().to_lowercase();
            out[0] = (0..n as usize)
                .find(|&i| text_of(v(2 + 2 * i)) == written)
                .map_or(v(1), |i| v(3 + 2 * i));
        }
        SymKind::ParseLength => {
            let x = v(0);
            let length = (!is_missing(x) && !x.is_nan())
                .then(|| texts.as_deref().and_then(|t| t.get(x)))
                .flatten()
                .and_then(crate::components::Length::parse);
            let (size, absolute) = length.map_or((f64::NAN, f64::NAN), |l| {
                (l.size, if l.absolute { 1.0 } else { 0.0 })
            });
            out[0] = size;
            out[1] = absolute;
        }
        SymKind::PanelLayout { n } => {
            let most = n as usize;
            // As a cast: none of a missing count.
            let n = (v(10) as usize).min(most);
            out[..2 * most + 3].fill(MISSING);
            let t = texts.as_deref();
            let text = |k: usize| {
                let x = v(k);
                if is_missing(x) || x.is_nan() {
                    None
                } else {
                    t.and_then(|t| t.get(x))
                }
            };
            let (widths, margins, gap, valigns) =
                crate::components::containers::table_layout::panel_layout(
                    n,
                    [text(0), text(1), text(2), text(3), text(4)],
                    [text(5), text(6), text(7), text(8), text(9)],
                );
            out[..n].copy_from_slice(&widths);
            out[most] = margins[0];
            out[most + 1] = margins[1];
            out[most + 2] = gap;
            for (o, a) in out[most + 3..].iter_mut().zip(valigns) {
                *o = crate::components::containers::table_layout::VALIGNS
                    .iter()
                    .position(|&v| v == a)
                    .map_or(2.0, |p| p as f64 + 1.0);
            }
        }
        SymKind::TableSetting(read) => {
            out[0] = {
                let t = texts.as_deref();
                let text = |k: usize| {
                    let x = v(k);
                    (!is_missing(x) && !x.is_nan())
                        .then(|| t.and_then(|t| t.get(x)))
                        .flatten()
                };
                let made = read.text(text);
                let number = read.number(text);
                match (made, texts.as_deref_mut()) {
                    (Some(made), Some(t)) => t.intern(&made),
                    _ => number,
                }
            };
        }
        SymKind::SizeText { percent } => {
            let missing = is_missing(v(0)) || v(0).is_nan();
            let normal = (!missing)
                .then(|| texts.as_deref().and_then(|t| t.get(v(0))))
                .flatten()
                .and_then(|text| text_ops::normal_size(text, percent));
            out[0] = match (normal, texts.as_deref_mut()) {
                (Some(normal), Some(t)) => t.intern(&normal),
                _ => v(1),
            };
        }
        SymKind::PlaceText { n } => {
            let place = v(0);
            out[0] = (place.fract() == 0.0 && place >= 1.0 && place <= f64::from(n))
                .then(|| v(1 + place as usize))
                .filter(|&x| !is_missing(x) && !x.is_nan())
                .unwrap_or_else(|| v(1));
        }
        SymKind::TextPlace { n } => {
            let t = texts.as_deref();
            let text_of = |x: f64| {
                if is_missing(x) {
                    ""
                } else {
                    t.and_then(|t| t.get(x)).unwrap_or("")
                }
            };
            let written = text_of(v(0)).trim().to_lowercase();
            out[0] = if written.is_empty() {
                0.0
            } else {
                (0..n as usize)
                    .find(|&i| text_of(v(1 + i)).trim().to_lowercase() == written)
                    .map_or(0.0, |i| (i + 1) as f64)
            };
        }
        SymKind::SheetEvaluated => {
            let grid = if is_missing(v(0)) {
                ""
            } else {
                texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("")
            };
            let (row, col) = (v(1), v(2));
            let shown = if row >= 0.0 && col >= 0.0 {
                formula::evaluated(grid, row as usize, col as usize)
            } else {
                String::new()
            };
            out[0] = match texts.as_deref_mut() {
                Some(t) => t.intern(&shown),
                None => f64::NAN,
            };
        }
        SymKind::TextItemsNamed { n, .. } => {
            let t = texts.as_deref();
            let text_of = |x: f64| {
                if is_missing(x) {
                    ""
                } else {
                    t.and_then(|t| t.get(x)).unwrap_or("")
                }
            };
            let named: Vec<&str> = (0..n as usize).map(|i| text_of(v(1 + i))).collect();
            out[0] = text_ops::items_named(text_of(v(0)), &named)
                .into_iter()
                .map(|i| 2f64.powi(i as i32))
                .sum();
        }
        SymKind::TextsRanked { n, .. } => {
            let n = n as usize;
            let ranks: Vec<f64> = (0..n).map(v).collect();
            let joined = {
                let t = texts.as_deref();
                let chosen: Vec<&str> = vector::chosen_places(&ranks)
                    .into_iter()
                    .map(|place| v(n + place - 1))
                    .map(|x| t.filter(|_| !is_missing(x)).and_then(|t| t.get(x)))
                    .map(|text| text.unwrap_or(""))
                    .filter(|text| !text.is_empty())
                    .collect();
                chosen.join(", ")
            };
            out[0] = match texts.as_deref_mut() {
                Some(t) => t.intern(&joined),
                None => f64::NAN,
            };
        }
        SymKind::TextOnBlank => {
            let t = texts.as_deref();
            let empty =
                is_missing(v(0)) || matches!(t.and_then(|t| t.get(v(0))).unwrap_or(""), "" | BLANK);
            out[0] = if empty { v(1) } else { v(0) };
        }
        SymKind::TextNumber => {
            let text = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
            out[0] = text.trim().parse::<f64>().unwrap_or(f64::NAN);
        }
        SymKind::Letters => {
            let (n, lowercase) = (v(0), v(1) == 1.0);
            out[0] = match texts {
                // A lookup: the compile interned every string the entry
                // may be (ADR 0074, ADR 0104), so it makes none.
                Some(t) if n >= 1.0 && n.fract() == 0.0 && n < 1e15 => t
                    .find(&texts::letters(n as u64, lowercase))
                    .unwrap_or(MISSING),
                _ => MISSING,
            };
        }
        SymKind::TextAsNumber { nan, latex } => {
            out[0] = if is_missing(v(0)) {
                MISSING
            } else {
                let text = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
                let x = match latex {
                    true => engine.number_of_latex(text),
                    false => engine.number_of_text(text),
                };
                // A text math reads as a math that is no number (`hello`)
                // is NaN; one it reads as the blank, or as one holding
                // it, is the blank (VALUES-2.8, #4335).
                if nan && is_missing(x) && {
                    let h = match latex {
                        true => engine.math_of_latex(text),
                        false => engine.math_of_text(text),
                    };
                    !engine.is_blank(h)
                } {
                    f64::NAN
                } else {
                    x
                }
            };
        }
        SymKind::BooleanWord { local } => {
            let word = engine.boolean_word(v(0) != 0.0 && !v(0).is_nan(), local);
            out[0] = texts.map_or(f64::NAN, |t| t.intern(word));
        }
        SymKind::DirectionWord => {
            let word = bezier_controls::word(v(0));
            out[0] = texts.map_or(f64::NAN, |t| t.intern(word));
        }
        SymKind::NormalizeBy { expand, to } => {
            let text = texts.as_deref().and_then(|t| t.get(v(1))).unwrap_or("none");
            let level = simplify_level(text).unwrap_or(Simplify::None);
            // Expanded rather than simplified when both are asked, as a
            // math whose `simplify` is written (`math::level_post`).
            let post = match level {
                Simplify::Full if expand && to == NormalizeFor::Math => Post::Expand,
                level => Post::of_level(level, expand),
            };
            out[0] = match handle(v(0)) {
                Some(h) if to == NormalizeFor::Content => {
                    let opts = crate::sym::CompareOpts {
                        syntactic: true,
                        simplify: level,
                        expand,
                        ..Default::default()
                    };
                    engine.before_compare(h, opts).to_value()
                }
                Some(h) => post.apply(engine, h).to_value(),
                None => v(0),
            };
        }
        SymKind::SubstitutePostOf { expand } => {
            let text = texts.as_deref().and_then(|t| t.get(v(0)));
            out[0] = crate::components::values::curve::post_code(text, expand, true);
        }
        SymKind::DirectionCode => {
            let text = if is_missing(v(0)) {
                ""
            } else {
                texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("")
            };
            out[0] = bezier_controls::code(text).unwrap_or(bezier_controls::SYMMETRIC);
        }
        SymKind::TextAsMath => {
            out[0] = if is_missing(v(0)) {
                MISSING
            } else {
                let text = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
                engine.math_of_text(text).to_value()
            };
        }
        SymKind::TextAsMathIn(read) => {
            out[0] = if is_missing(v(0)) {
                MISSING
            } else {
                let texts = texts.as_deref();
                let text = texts.and_then(|t| t.get(v(0))).unwrap_or("");
                let functions = read.functions.map(|id| {
                    let words = texts.and_then(|t| t.get(id.to_value())).unwrap_or("");
                    words.split_whitespace().map(str::to_string).collect()
                });
                let opts = crate::sym::ParseOpts {
                    latex: read.latex,
                    no_split: read.no_split,
                    scientific: read.scientific,
                    function_symbols: functions,
                    ..Default::default()
                };
                engine.math_of_text_as(text, &opts).to_value()
            };
        }
        SymKind::TextListAsMath => {
            out[0] = if is_missing(v(0)) {
                MISSING
            } else {
                let text = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
                let items: Vec<Handle> = text_ops::split(text, text_ops::SplitBy::ListEntry)
                    .iter()
                    .map(|item| engine.math_of_text(item))
                    .collect();
                engine.list(&items).to_value()
            };
        }
        SymKind::ShownTextAsMath => {
            out[0] = if is_missing(v(0)) {
                MISSING
            } else {
                let text = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
                engine
                    .math_of_text(&crate::sym::display::unicode_to_super_subscripts(text))
                    .to_value()
            };
        }
        SymKind::EntryAsMath {
            split,
            scientific,
            union_from_u,
            any,
        } => {
            let text = |k: usize| {
                texts
                    .as_deref()
                    .and_then(|t| t.get(v(k)))
                    .filter(|_| !is_missing(v(k)))
            };
            let latex = text(1).unwrap_or("");
            let words = |t: &str| t.split_whitespace().map(str::to_string).collect::<Vec<_>>();
            let remove_strings = words(text(2).unwrap_or(""));
            let removed = crate::sym::latex_input::remove_strings(latex, &remove_strings);
            let read = match any {
                true => !is_missing(v(1)),
                false => !is_missing(v(0)) && removed != latex,
            };
            out[0] = if !read {
                v(0)
            } else {
                let opts = crate::sym::ParseOpts {
                    latex: true,
                    no_split: !split,
                    scientific,
                    function_symbols: text(3).map(words),
                    input_latex: Some(crate::sym::InputLatex {
                        remove_strings,
                        union_from_u,
                    }),
                    ..Default::default()
                };
                engine
                    .parse_as(latex, Some(&opts))
                    .map_or(v(0), |h| h.to_value())
            };
        }
        SymKind::LatexAsMath => {
            out[0] = if is_missing(v(0)) {
                MISSING
            } else {
                let text = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
                // A blank to write on is the blank, as in its text (#4267).
                let text = text.replace(crate::sym::MATH_BLANK_LATEX, "\u{ff3f}");
                engine.math_of_latex(&text).to_value()
            };
        }
        SymKind::NotationText { rows } => {
            out[0] = if is_missing(v(0)) {
                MISSING
            } else {
                let latex = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
                let shown = engine.notation_text(latex, rows);
                match texts {
                    Some(t) => t.intern(&shown),
                    None => f64::NAN,
                }
            };
        }
        SymKind::DelimitedLatex => {
            out[0] = if is_missing(v(0)) {
                MISSING
            } else {
                let latex = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
                let shown = text_ops::delimited_latex(latex);
                match texts {
                    Some(t) => t.intern(&shown),
                    None => f64::NAN,
                }
            };
        }
        SymKind::QuotedText { single } => {
            out[0] = if is_missing(v(0)) {
                MISSING
            } else {
                let text = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
                let shown = match single {
                    true => format!("\u{2018}{text}\u{2019}"),
                    false => format!("\u{201c}{text}\u{201d}"),
                };
                match texts {
                    Some(t) => t.intern(&shown),
                    None => f64::NAN,
                }
            };
        }
        SymKind::DelimitedText => {
            out[0] = if is_missing(v(0)) {
                MISSING
            } else {
                let text = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
                let shown = engine.delimited_text(text);
                match texts {
                    Some(t) => t.intern(&shown),
                    None => f64::NAN,
                }
            };
        }
        SymKind::LetterNumber => {
            let text = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
            out[0] = texts::letters_number(text).unwrap_or(f64::NAN);
        }
        // A lookup: the compile interned every operator it may name (ADR
        // 0102), so it makes no string.
        SymKind::MathOperator => {
            let name = match handle(v(0)) {
                Some(h) => crate::sym::extract::operator(engine.expr(h)),
                None => String::new(),
            };
            out[0] = texts
                .as_deref_mut()
                .and_then(|t| t.find(&name))
                .unwrap_or(MISSING);
        }
        SymKind::LettersLowercase => {
            let text = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
            out[0] = if text.chars().all(|c| c.is_ascii_uppercase()) {
                0.0
            } else {
                1.0
            };
        }
        // Placeholder text, interned as a join's (ADR 0119).
        SymKind::EmptyText => {
            out[0] = match texts.as_deref_mut() {
                Some(t) => t.intern(""),
                None => f64::NAN,
            };
        }
        SymKind::Lorem => {
            let made = lorem::text(
                v(0),
                v(1),
                v(2),
                lorem::Bounds {
                    sentences: (v(3), v(4)),
                    words: (v(5), v(6)),
                },
            );
            out[0] = match (made, texts) {
                (None, _) => MISSING,
                (Some(text), Some(t)) => t.intern(&text),
                (Some(_), None) => f64::NAN,
            };
        }
        // chemistry group
        SymKind::Chem { f, words } => {
            let vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            out[0] = crate::sym::chemistry::run((f, words), engine, texts, &vals);
        }
        // math-operators group
        SymKind::SubstituteText => {
            let opts = text_ops::ReplaceOpts {
                match_case: v(3) == 1.0,
                whole_word: v(4) == 1.0,
                preserve_case: v(5) == 1.0,
            };
            let missing = |k: usize| is_missing(v(k)) || v(k).is_nan();
            out[0] = if missing(0) || missing(1) || missing(2) {
                v(0)
            } else {
                let text = |k: usize| texts.as_deref().and_then(|t| t.get(v(k))).unwrap_or("");
                let replaced = text_ops::replace(text(0), text(1), text(2), opts);
                match texts.as_deref_mut() {
                    Some(t) => t.intern(&replaced),
                    None => f64::NAN,
                }
            };
        }
        SymKind::SplitCount { by } => {
            out[0] = if is_missing(v(0)) || v(0).is_nan() {
                0.0
            } else {
                let text = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
                text_ops::split(text, by).len() as f64
            };
        }
        SymKind::SplitPiece => {
            let by = text_ops::SplitBy::from_code(v(2));
            let text = if is_missing(v(0)) || v(0).is_nan() {
                None
            } else {
                texts.as_deref().and_then(|t| t.get(v(0)))
            };
            let k = v(1);
            let piece = text.and_then(|text| {
                let pieces = text_ops::split(text, by);
                (k >= 1.0 && k.fract() == 0.0)
                    .then(|| pieces.into_iter().nth(k as usize - 1))
                    .flatten()
            });
            out[0] = match (piece, texts) {
                (Some(piece), Some(t)) => t.intern(&piece),
                _ => MISSING,
            };
        }
        SymKind::TextListJoin { n, lists } => {
            let items: Vec<String> = (0..n as usize)
                .flat_map(|k| {
                    let text = texts.as_deref().and_then(|t| t.get(v(k))).unwrap_or("");
                    text_ops::joined_items(text, k < 64 && lists >> k & 1 == 1)
                })
                .collect();
            if let Some(t) = texts {
                out[0] = t.intern(&items.join(", "));
            }
        }
        SymKind::Pluralized { given } => {
            let text = texts.as_deref().and_then(|t| {
                let read = |x: f64| (!x.is_nan()).then(|| t.get(x)).flatten();
                let number = given.then(|| v(2));
                plural::pluralized(read(v(0))?, read(v(1)), number)
            });
            out[0] = match (text, texts) {
                (Some(text), Some(t)) => t.intern(&text),
                _ => v(0),
            };
        }
        SymKind::SplitJoined => {
            let by = text_ops::SplitBy::from_code(v(1));
            let text = (!is_missing(v(0)) && !v(0).is_nan())
                .then(|| texts.as_deref().and_then(|t| t.get(v(0))))
                .flatten()
                .map(|text| {
                    let pieces = text_ops::split(text, by);
                    let pieces: Vec<&str> = pieces.iter().map(|p| p.trim()).collect();
                    pieces.join(", ")
                });
            out[0] = match (text, texts) {
                (Some(text), Some(t)) => t.intern(&text),
                _ => v(0),
            };
        }
        SymKind::EmptyIfMissing { text: true } => {
            out[0] = match texts.as_deref_mut() {
                Some(t) if is_missing(v(0)) => t.intern(""),
                _ => v(0),
            };
        }
        SymKind::GroupedText => {
            let text = (!is_missing(v(0)) && !v(0).is_nan())
                .then(|| texts.as_deref().and_then(|t| t.get(v(0))))
                .flatten()
                .map(|text| {
                    let samples = texts.as_deref().and_then(|t| t.get(v(1)));
                    text_ops::group_leading_number(text, samples.unwrap_or_default())
                });
            out[0] = match (text, texts) {
                (Some(text), Some(t)) => t.intern(&text),
                _ => v(0),
            };
        }
        SymKind::HasLatex => {
            let text = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
            out[0] = if is_missing(v(0)) {
                0.0
            } else {
                f64::from(u8::from(text_ops::label_has_latex(text)))
            };
        }
        SymKind::TextLength => {
            // Of the value a reader sees: each run of spaces and line breaks
            // one space, a run at an end included (VALUES-2.10), none for a
            // missing text. Counted as characters a reader sees (graphemes,
            // an emoji with its skin tone one), as a text's `characters` are.
            let text = texts.as_deref().and_then(|t| t.get(v(0))).unwrap_or("");
            let collapsed = crate::components::values::text::one_space_each(text);
            out[0] = text_ops::graphemes(collapsed.as_deref().unwrap_or(text)).len() as f64;
        }
        SymKind::MathText {
            latex,
            number,
            rounded,
            plain,
        } => {
            // As `Document::display_settings` reads one component's own
            // settings: digits and decimals together when either is given.
            let mut d = crate::sym::Display::default();
            let given = |x: f64| (!x.is_nan()).then_some(x);
            if given(v(2)).is_some() || given(v(3)).is_some() {
                d.digits = given(v(2)).unwrap_or(0.0);
                d.decimals = given(v(3)).unwrap_or(f64::NEG_INFINITY);
            } else if rounded {
                d.digits = 14.0;
            }
            if let Some(x) = given(v(4)) {
                d.small_as_zero = x;
            }
            if let Some(x) = given(v(5)) {
                d.pad_zeros = x != 0.0;
            }
            if let Some(x) = given(v(6)) {
                d.avoid_scientific_notation = x != 0.0;
            }
            // A type whose value is never blank has no `displayBlanks`.
            if let Some(x) = (inputs.len() > 7).then(|| v(7)).and_then(given) {
                d.show_blanks = x != 0.0;
            }
            if latex && plain {
                d.show_blanks = false;
            }
            // A math lowered to numbers shows its text as written, its
            // input 8 where it has one (#3471).
            let written = (inputs.len() > 8 && !is_missing(v(1)))
                .then(|| handle(v(8)))
                .flatten();
            // A number that is a math, a coordinate `a` or `1/2` (ADR 0139,
            // ADR 0141).
            let symbolic = || symbolic_handle(v(1)).map(Handle::new);
            let shown = match handle(v(0))
                .or(written)
                .filter(|_| !number)
                .or_else(|| symbolic().filter(|_| !number || plain))
            {
                Some(h) if latex => engine.display_latex(h, &d),
                Some(h) if plain && !number => engine.display_plain_text(h, &d),
                Some(h) => engine.display_text(h, &d),
                None if is_missing(v(1)) || (v(1).is_nan() && is_missing(v(0))) => {
                    if d.show_blanks {
                        BLANK.to_string()
                    } else {
                        String::new()
                    }
                }
                None if latex => d.number_latex(v(1)),
                // A math's numbers' scripts in Unicode (`1.54 * 10⁻¹⁷`), as
                // its expression's are; a number's as written.
                None if number || plain => d.number_text(v(1)),
                None => crate::sym::display::super_subscripts_to_unicode(&d.number_text(v(1))),
            };
            out[0] = match texts {
                Some(t) => t.intern(&shown),
                None => f64::NAN,
            };
        }
        SymKind::OdeLatex { n, kinds, tagged } => {
            let mut vals: Vec<f64> = inputs.iter().map(|c| cells[c.index()]).collect();
            let number = if tagged { vals.pop() } else { None };
            let mut latex = crate::sym::ode::Inputs {
                n: n as usize,
                kinds,
                vals: &vals,
            }
            .latex(engine);
            // Numbered, its first line is tagged with its number.
            if let Some(number) = number.filter(|v| v.is_finite()) {
                let tag = format!("\\tag{{{}}}", crate::program::texts::js_number_text(number));
                latex = latex.replacen("\\notag", &tag, 1);
            }
            out[0] = match texts {
                Some(t) => t.intern(&latex),
                None => f64::NAN,
            };
        }
        _ => unreachable!("not a text operation"),
    }
}

/// The parameter `t` whose point `(t, f(t))` (`(f(t), t)` when `flipped`)
/// is nearest a point, `vals` as [`SymKind::NearestAlong`] reads them. The
/// nearest is no farther than the point the asked one is over, which
/// bounds the search; the best of evenly spaced samples there is refined
/// between its neighbors, as the current core's `getNearestPointFunctionCurve`
/// does. A point with a coordinate that is no number is held in the
/// domain.
fn nearest_along(engine: &mut Engine, vals: &[f64], flipped: bool) -> f64 {
    const STEPS: usize = 1000;
    const FINER: usize = 32;
    let (head, f) = vals.split_at(6);
    let [mut u, mut v, mut su, mut sv] = [head[0], head[1], head[2], head[3]];
    if flipped {
        (u, v, su, sv) = (v, u, sv, su);
    }
    let held = vector::into_domain(u, &f[..DOMAIN_CELLS]);
    if !(u.is_finite() && v.is_finite()) {
        return held;
    }
    let mut over = [f64::NAN];
    eval_function(engine, f, &[u], &mut over);
    let far = ((over[0] - v) / sv * su).abs();
    let bound = |x: f64, none: f64| if x.is_nan() { none } else { x };
    let pad = bound((head[5] - head[4]) * 0.1, 0.0);
    let mut lo = bound(f[0], f64::NEG_INFINITY).max(bound(head[4] - pad, f64::NEG_INFINITY));
    let mut hi = bound(f[1], f64::INFINITY).min(bound(head[5] + pad, f64::INFINITY));
    if far.is_finite() && u - far <= hi && u + far >= lo {
        (lo, hi) = (lo.max(u - far), hi.min(u + far));
    }
    // No bound at all: a function with no value there, outside a graph.
    if !lo.is_finite() {
        lo = u.min(bound(hi, u)) - 10.0;
    }
    if !hi.is_finite() {
        hi = u.max(lo) + 10.0;
    }
    if lo.partial_cmp(&hi) != Some(std::cmp::Ordering::Less) {
        return held;
    }
    // An end that is not in an open domain, a little in from it.
    let mut ends = [f64::NAN; 2];
    eval_function(engine, f, &[lo, hi], &mut ends);
    let inset = (hi - lo) * 1e-5;
    if !ends[0].is_finite() {
        lo += inset;
    }
    if !ends[1].is_finite() {
        hi -= inset;
    }
    let mut nearest = |lo: f64, hi: f64, steps: usize| -> Option<(f64, f64)> {
        let step = (hi - lo) / steps as f64;
        let mut ts: Vec<f64> = (0..steps).map(|i| lo + step * i as f64).collect();
        ts.push(hi);
        let mut ys = vec![f64::NAN; ts.len()];
        eval_function(engine, f, &ts, &mut ys);
        let d2 = |t: f64, y: f64| ((t - u) / su).powi(2) + ((y - v) / sv).powi(2);
        let at = (ts.into_iter().zip(ys))
            .map(|(t, y)| (t, d2(t, y)))
            .filter(|(_, d)| d.is_finite())
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        Some((at.0, step))
    };
    let Some((mut t, mut step)) = nearest(lo, hi, STEPS) else {
        return held;
    };
    // Each round a sixteenth as wide, to the precision a least distance has.
    for _ in 0..6 {
        match nearest((t - step).max(lo), (t + step).min(hi), FINER) {
            Some(finer) => (t, step) = finer,
            None => break,
        }
    }
    t
}

/// The point of a parametric curve nearest a point, `vals` as
/// [`SymKind::NearestOnCurve`] reads them ([`nearest_by`]).
fn nearest_on_curve(engine: &mut Engine, vals: &[f64]) -> [f64; 2] {
    let (fx, fy) = vals[6..].split_at(DOMAIN_CELLS + PIECE_CELLS);
    nearest_by(&vals[..6], |ts, xs, ys| {
        eval_function(engine, fx, ts, xs);
        eval_function(engine, fy, ts, ys);
    })
}

/// The point of a curve nearest a point, `head` the point, the scales
/// distances are measured in and the range of the curve's parameter, and
/// `at` the curve's x and y at given parameters: the best of evenly
/// spaced parameters over the range, refined between its neighbors, as
/// [`nearest_along`] refines; where it was asked to be where the curve
/// has no point there.
fn nearest_by(head: &[f64], mut at: impl FnMut(&[f64], &mut [f64], &mut [f64])) -> [f64; 2] {
    const STEPS: usize = 1000;
    const FINER: usize = 32;
    let [u, v, su, sv, lo, hi] = [head[0], head[1], head[2], head[3], head[4], head[5]];
    let asked = [u, v];
    if !(u.is_finite() && v.is_finite() && lo.is_finite() && hi.is_finite()) || lo > hi {
        return asked;
    }
    let mut nearest = |lo: f64, hi: f64, steps: usize| -> Option<(f64, f64, [f64; 2])> {
        let step = (hi - lo) / steps as f64;
        let mut ts: Vec<f64> = (0..steps).map(|i| lo + step * i as f64).collect();
        ts.push(hi);
        let mut xs = vec![f64::NAN; ts.len()];
        let mut ys = vec![f64::NAN; ts.len()];
        at(&ts, &mut xs, &mut ys);
        let d2 = |x: f64, y: f64| ((x - u) / su).powi(2) + ((y - v) / sv).powi(2);
        let best = (0..ts.len())
            .map(|i| (ts[i], d2(xs[i], ys[i]), [xs[i], ys[i]]))
            .filter(|(_, d, _)| d.is_finite())
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        Some((best.0, step, best.2))
    };
    let Some((mut t, mut step, mut point)) = nearest(lo, hi, STEPS) else {
        return asked;
    };
    // Each round a sixteenth as wide, to the precision a least distance has.
    for _ in 0..6 {
        match nearest((t - step).max(lo), (t + step).min(hi), FINER) {
            Some(finer) => (t, step, point) = finer,
            None => break,
        }
    }
    point
}

/// A function given as its domain and pieces (`f`: [`DOMAIN_CELLS`] cells,
/// then [`PIECE_CELLS`] per piece; [`SymKind::EvalFunction`]) at each of
/// `xs`, into `out`: the first piece whose own domain holds `x`, a blank
/// where the function's domain or every piece leaves `x` out
/// (function.domain, #5268), NaN at no number. Each piece is evaluated once
/// at every `x` it takes.
pub fn eval_function(engine: &mut Engine, f: &[f64], xs: &[f64], out: &mut [f64]) {
    for (o, x) in out.iter_mut().zip(xs) {
        *o = if x.is_nan() { f64::NAN } else { MISSING };
    }
    let (domain, pieces) = f.split_at(DOMAIN_CELLS);
    let mut todo: Vec<usize> = (0..xs.len())
        .filter(|&i| in_domain(xs[i], domain, false))
        .collect();
    for piece in pieces.as_chunks::<PIECE_CELLS>().0 {
        if todo.is_empty() {
            break;
        }
        let (taken, rest): (Vec<usize>, Vec<usize>) = todo
            .into_iter()
            .partition(|&i| in_domain(xs[i], &piece[2..], true));
        todo = rest;
        for &i in &taken {
            out[i] = f64::NAN;
        }
        let (Some(h), Some(var)) = (
            handle(piece[0]),
            handle(piece[1]).and_then(|v| engine.variable_name(v)),
        ) else {
            continue;
        };
        let at: Vec<f64> = taken.iter().map(|&i| xs[i]).collect();
        let mut ys = vec![f64::NAN; at.len()];
        if let Some(spline) = spline_pieces(engine, h, piece[1]) {
            // An interpolated function's pieces as one value (ADR 0061):
            // its pieces, each in the piece's variable.
            let mut g = vec![f64::NEG_INFINITY, f64::INFINITY, 0.0, 0.0];
            g.extend(spline);
            eval_function(engine, &g, &at, &mut ys);
        } else if at.len() == 1 {
            ys[0] = engine.evaluate(h, Some((&var, at[0])));
        } else if !at.is_empty() {
            engine.evaluate_many(h, &var, &at, &mut ys);
        }
        for (&i, y) in taken.iter().zip(ys) {
            out[i] = y;
        }
    }
}

/// Whether the function `f`, given as [`eval_function`] reads it, is
/// defined at the number `x`: its domain holds `x`, and so does a piece's
/// that has a formula there, down to the pieces of one that is pieces.
fn defined_at(engine: &mut Engine, f: &[f64], x: f64) -> bool {
    let (domain, pieces) = f.split_at(DOMAIN_CELLS);
    if !in_domain(x, domain, false) {
        return false;
    }
    let pieces = pieces.as_chunks::<PIECE_CELLS>().0;
    let Some(piece) = pieces.iter().find(|p| in_domain(x, &p[2..], true)) else {
        return false;
    };
    let (Some(h), Some(_)) = (
        handle(piece[0]),
        handle(piece[1]).and_then(|v| engine.variable_name(v)),
    ) else {
        return false;
    };
    match spline_pieces(engine, h, piece[1]) {
        Some(spline) => {
            let mut g = vec![f64::NEG_INFINITY, f64::INFINITY, 0.0, 0.0];
            g.extend(spline);
            defined_at(engine, &g, x)
        }
        None => true,
    }
}

/// The piece `p` ([`PIECE_CELLS`]) of a piecewise function onto `out`:
/// where its expression is pieces (it is a piecewise function, or one made
/// from one), those, each cut to its domain, and so on down. The `xScale`
/// of each onto `scales`: `given`, else its own, else 1.
fn flat_pieces(
    engine: &mut Engine,
    p: &[f64],
    given: Option<f64>,
    out: &mut Vec<f64>,
    scales: &mut Vec<f64>,
) {
    let handle = handle(p[0]);
    match handle.and_then(|h| spline_pieces(engine, h, p[1])) {
        Some(sub) => {
            let own = handle.map_or(Vec::new(), |h| {
                crate::sym::piecewise::scales_of_pieces(engine.expr(h))
            });
            for (k, q) in sub.as_chunks::<PIECE_CELLS>().0.iter().enumerate() {
                let mut cut = [0.0; PIECE_CELLS];
                cut[..2].copy_from_slice(&q[..2]);
                cut[2..].copy_from_slice(&domain_within(&q[2..], &p[2..]));
                let given = given.or_else(|| own.get(k).copied().flatten());
                flat_pieces(engine, &cut, given, out, scales);
            }
        }
        None => {
            out.extend_from_slice(p);
            scales.push(given.unwrap_or(1.0));
        }
    }
}

/// The part of the piece domain `d` within the piece domain `within`
/// ([`in_domain`]'s cells): no domain where either is none.
fn domain_within(d: &[f64], within: &[f64]) -> [f64; DOMAIN_CELLS] {
    if d[..2].iter().chain(&within[..2]).any(|v| v.is_nan()) {
        return [f64::NAN; DOMAIN_CELLS];
    }
    let end = |a: (f64, f64), b: (f64, f64), lo: bool| {
        let first = if lo { a.0 > b.0 } else { a.0 < b.0 };
        match (first, a.0 == b.0) {
            (_, true) => (a.0, if a.1 != 0.0 && b.1 != 0.0 { 1.0 } else { 0.0 }),
            (true, false) => a,
            (false, false) => b,
        }
    };
    let (lo, lo_closed) = end((d[0], d[2]), (within[0], within[2]), true);
    let (hi, hi_closed) = end((d[1], d[3]), (within[1], within[3]), false);
    [lo, hi, lo_closed, hi_closed]
}

/// The pieces an interpolated function's `pieces` value `h` holds (ADR
/// 0061: a list of tuples, each a piece's expression and its domain's
/// endpoints and closedness), as [`eval_function`] reads pieces, each in
/// the variable the math cell `var` holds; `None` when `h` is no such
/// list.
pub(crate) fn spline_pieces(engine: &mut Engine, h: Handle, var: f64) -> Option<Vec<f64>> {
    use math_expressions::{Expr, MathConst, expr::SeqKind};
    let Expr::Seq(SeqKind::List, list) = engine.expr(h) else {
        return None;
    };
    let list = list.clone();
    let number = |e: &Expr| match e {
        Expr::Num(n) => n.to_f64(),
        Expr::Const(MathConst::Inf) => f64::INFINITY,
        Expr::Const(MathConst::NegInf) => f64::NEG_INFINITY,
        _ => f64::NAN,
    };
    let mut f = Vec::with_capacity(list.len() * PIECE_CELLS);
    for piece in &list {
        let Expr::Seq(SeqKind::Tuple, parts) = piece else {
            return None;
        };
        // The domain, and maybe the piece's `xScale` after it, which only
        // the search for its extrema reads (`flat_pieces`).
        let [e, rest @ ..] = &parts[..] else {
            return None;
        };
        let (rest, _) = rest.split_at_checked(DOMAIN_CELLS)?;
        f.push(engine.store(e.clone()).to_value());
        f.push(var);
        f.extend(rest.iter().map(number));
    }
    Some(f)
}

/// The value of [`SymKind::SubstituteFunction`] of the inputs `vals`.
fn substitute_function(engine: &mut Engine, vals: &[f64]) -> Handle {
    // What applies another function (`sym::applied`) is evaluated
    // as that has it, a domain's end among it, and shown as its
    // formula where the input is no number.
    let applied = handle(vals[9]).is_some_and(|h| crate::sym::applied::has(engine.expr(h)));
    // One interpolated has no formula, but its pieces.
    let pieces = handle(vals[9])
        .is_some_and(|h| crate::sym::piecewise::rows_of_pieces(engine.expr(h)).is_some());
    let expr = if applied || pieces { vals[9] } else { vals[7] };
    let h = eval_function_at(
        engine,
        vals[0] == 1.0,
        substitute_post(vals[1]),
        &vals[2..6],
        [vals[6], expr, vals[8]],
        &vals[10..],
    );
    match applied {
        true => crate::sym::applied::shown(engine, h),
        false => h,
    }
}

/// The function whose domains, expression and variables are the math
/// cells `f` at the math cells `inputs` (ADR 0081), as
/// [`SymKind::SubstituteFunction`] computes it: symbolically, `post`
/// applied, or numerically; `domain` the one variable's where `f` holds
/// none.
pub fn eval_function_at(
    engine: &mut Engine,
    symbolic: bool,
    post: Post,
    domain: &[f64],
    [domains, expr, vars]: [f64; 3],
    inputs: &[f64],
) -> Handle {
    let blank = engine.blank();
    // No formula (a derivative of an interpolated function): no number,
    // as the current core's numeric counterpart gives.
    // One of an empty input is the blank (VALUES-2.3).
    let Some(e) = handle(expr) else {
        return match symbolic || is_missing(expr) {
            true => blank,
            false => engine.num(f64::NAN),
        };
    };
    let Some(names) = handle(vars).and_then(|v| engine.symbols(v)) else {
        return blank;
    };
    // An input with no value (an empty math input) is the blank, which a
    // symbolic evaluation puts in.
    let Some(xs) = inputs
        .iter()
        .map(|&x| handle(x).or(symbolic.then_some(blank)))
        .collect::<Option<Vec<_>>>()
    else {
        return blank;
    };
    // One that is a list is its items, an input each, as the current core
    // gives them; a tuple or a vector is one input (LISTS-1.7, #4759), so a
    // function of two variables given one is the blank, and one of one
    // variable is at the tuple.
    let xs: Vec<Handle> = xs
        .into_iter()
        .flat_map(|x| match engine.is_list(x.to_value()) {
            true => engine.entries(x).unwrap_or_else(|| vec![x]),
            false => vec![x],
        })
        .collect();
    if xs.len() != names.len() {
        return blank;
    }
    // A blank input is put in where a symbolic evaluation substitutes
    // (`＿^{2} + 1`), as the current core does; a numeric one has no
    // number.
    if !symbolic && xs.iter().any(|&x| engine.is_blank(x)) {
        return blank;
    }
    let values: Vec<f64> = xs.iter().map(|&x| engine.evaluate(x, None)).collect();
    // Outside a domain where every input is a number, as the current
    // core checks one.
    let domains = match handle(domains) {
        Some(d) => engine.numbers(d),
        None => Some(domain.to_vec()),
    }
    .filter(|d| d.len() == DOMAIN_CELLS * values.len());
    if let Some(domains) = domains
        && values.iter().all(|v| !v.is_nan())
        && values
            .iter()
            .zip(domains.as_chunks::<DOMAIN_CELLS>().0)
            .any(|(&v, d)| !in_domain(v, d, false))
    {
        return blank;
    }
    // A function through points or in pieces, given inputs besides its one,
    // has its value there whatever they are (function.from-function, #5206).
    if crate::sym::piecewise::rows_of_pieces(engine.expr(e)).is_some() {
        let var = engine
            .store(math_expressions::Expr::sym(&names[0]))
            .to_value();
        let mut f = vec![f64::NEG_INFINITY, f64::INFINITY, 0.0, 0.0];
        f.extend(spline_pieces(engine, e, var).unwrap_or_default());
        let mut y = [f64::NAN];
        eval_function(engine, &f, &values[..1], &mut y);
        return engine.value(y[0]);
    }
    if symbolic {
        if xs.contains(&too_long()) {
            return too_long();
        }
        let Some(xs) = xs
            .into_iter()
            .map(|x| engine.bounded_input(x))
            .collect::<Option<Vec<_>>>()
        else {
            return too_long();
        };
        let h = engine.substitute_all(e, &names, &xs);
        // Too long to simplify, and of no number.
        if values.iter().any(|v| v.is_nan()) && !engine.is_bounded(h) {
            return too_long();
        }
        post.apply(engine, h)
    } else {
        engine.evaluate_all(e, &names, &values)
    }
}

/// How a point of a [`SymKind::SampleBezier`] has its control vectors
/// given (its last cell): both found from the spline, both given, or one
/// given and the other found from the spline on that side alone, as the
/// current core's `controlVectors` directions `none`, `symmetric` or
/// `both`, `previous` and `next`.
pub mod bezier_controls {
    /// No point of the spline, nor is any after it: one past the count of a
    /// curve whose points a value counts (#5262).
    pub const NO_POINT: f64 = -1.0;
    /// Both found from the spline, toward its neighbors.
    pub const NONE: f64 = 0.0;
    /// Both given.
    pub const BOTH: f64 = 1.0;
    /// The one toward the previous point given.
    pub const PREVIOUS: f64 = 2.0;
    /// The one toward the next point given.
    pub const NEXT: f64 = 3.0;
    /// One given, toward the previous point, the other its opposite
    /// (ADR 0091; [`VecOp::BezierControl`](crate::program::VecOp::BezierControl)'s
    /// alone, which [`SymKind::SampleBezier`](crate::program::SymKind::SampleBezier)
    /// reads as both given).
    pub const SYMMETRIC: f64 = 4.0;

    /// Each direction's word, at its code.
    pub const WORDS: [&str; 5] = ["none", "both", "previous", "next", "symmetric"];

    /// The word of `code`, `none` for one that is no direction's.
    pub fn word(code: f64) -> &'static str {
        (0..WORDS.len())
            .find(|&i| i as f64 == code)
            .map_or(WORDS[0], |i| WORDS[i])
    }

    /// The code of the direction `text` names, in any case and with the
    /// spaces around it left out; none for any other text.
    pub fn code(text: &str) -> Option<f64> {
        let text = text.trim();
        WORDS
            .iter()
            .position(|w| w.eq_ignore_ascii_case(text))
            .map(|i| i as f64)
    }
}

/// The control vector toward the previous point of a spline through `p1`,
/// `p2`, `p3` at `p2` (either neighbor may be missing, reflected from the
/// other), as the current core's `calculateControlVectorFromSpline`; NaN
/// when `p2` or both neighbors are missing.
fn spline_vector(
    tension: f64,
    uniform: bool,
    p1: Option<[f64; 2]>,
    p2: [f64; 2],
    p3: Option<[f64; 2]>,
) -> [f64; 2] {
    let reflect = |p: [f64; 2]| [2.0 * p2[0] - p[0], 2.0 * p2[1] - p[1]];
    let (p1, p3) = match (p1, p3) {
        (Some(p1), Some(p3)) => (p1, p3),
        (None, Some(p3)) => (reflect(p3), p3),
        (Some(p1), None) => (p1, reflect(p1)),
        (None, None) => return [f64::NAN; 2],
    };
    if uniform {
        return [0, 1].map(|d| -tension * (p3[d] - p1[d]) / 3.0);
    }
    let dist = |a: [f64; 2], b: [f64; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    let eps = 2.0 * f64::EPSILON;
    let mut dt0 = dist(p1, p2).sqrt();
    let mut dt1 = dist(p2, p3).sqrt();
    if dt1 < eps {
        dt1 = 1.0;
    }
    if dt0 < eps {
        dt0 = dt1;
    }
    [0, 1].map(|d| {
        let t1 = (p2[d] - p1[d]) / dt0 - (p3[d] - p1[d]) / (dt1 + dt0) + (p3[d] - p2[d]) / dt1;
        -(t1 * tension * (dt0 * dt1).sqrt()) / 3.0
    })
}

/// The points of a Bézier spline ([`SymKind::SampleBezier`]'s inputs after
/// the tension), to the first that is none ([`bezier_controls::NO_POINT`]).
fn bezier_points_given(pts: &[f64]) -> &[f64] {
    let n = pts
        .chunks_exact(BEZIER_POINT_CELLS)
        .take_while(|p| p[BEZIER_POINT_CELLS - 1] != bezier_controls::NO_POINT)
        .count();
    &pts[..n * BEZIER_POINT_CELLS]
}

/// The control vectors of each point of a Bézier spline
/// ([`SymKind::SampleBezier`]'s inputs after the tension), toward the
/// previous point and toward the next, as the current core's `<curve>`
/// finds them.
pub fn bezier_control_vectors(tension: f64, uniform: bool, pts: &[f64]) -> Vec<[[f64; 2]; 2]> {
    let n = pts.len() / BEZIER_POINT_CELLS;
    let at = |i: usize| -> [f64; 2] {
        let p = &pts[i * BEZIER_POINT_CELLS..];
        [p[0], p[1]]
    };
    (0..n)
        .map(|i| {
            let p = &pts[i * BEZIER_POINT_CELLS..(i + 1) * BEZIER_POINT_CELLS];
            let prev = (i > 0).then(|| at(i - 1));
            let next = (i + 1 < n).then(|| at(i + 1));
            let given = [[p[2], p[3]], [p[4], p[5]]];
            // One side alone, from the neighbor on that side, or at an end
            // from the other.
            let toward = |side| spline_vector(tension, uniform, side, at(i), None);
            match p[6] {
                bezier_controls::BOTH => given,
                bezier_controls::PREVIOUS => [given[0], toward(next.or(prev))],
                bezier_controls::NEXT => [toward(prev.or(next)), given[1]],
                _ => {
                    let v = spline_vector(tension, uniform, prev, at(i), next);
                    [v, [-v[0], -v[1]]]
                }
            }
        })
        .collect()
}

/// Each segment's cubic of a Bézier spline ([`SymKind::SampleBezier`]'s
/// inputs `f`), per coordinate its coefficients from the constant up, as
/// the current core's `splineCoeffs`: segment `i` from point `i` to point
/// `i + 1`, leaving along point `i`'s control vector toward the next and
/// arriving along point `i + 1`'s toward the previous.
fn bezier_coeffs(f: &[f64], uniform: bool) -> Vec<[[f64; 4]; 2]> {
    let pts = bezier_points_given(&f[1..]);
    let n = pts.len() / BEZIER_POINT_CELLS;
    if n < 2 {
        return Vec::new();
    }
    let cv = bezier_control_vectors(f[0], uniform, pts);
    let at = |i: usize, d: usize| pts[i * BEZIER_POINT_CELLS + d];
    (0..n - 1)
        .map(|i| {
            [0, 1].map(|d| {
                let (x1, x2) = (at(i, d), at(i + 1, d));
                let (t1, t2) = (3.0 * cv[i][1][d], -3.0 * cv[i + 1][0][d]);
                [
                    x1,
                    t1,
                    -3.0 * x1 + 3.0 * x2 - 2.0 * t1 - t2,
                    2.0 * x1 - 2.0 * x2 + t1 + t2,
                ]
            })
        })
        .collect()
}

/// Where on a Bézier spline ([`SymKind::BezierPoints`]) coordinate `kind`'s
/// derivative is 0 (0 for x, 1 for y), or its curvature changes sign (2):
/// on each segment the roots in [0, 1] of a quadratic, a root at a
/// segment's start skipped when the segment before ended on one, as the
/// current core's `allXCriticalPoints`, `allYCriticalPoints` and
/// `allCurvatureChangePoints`.
fn bezier_points(f: &[f64], kind: u8, uniform: bool) -> Vec<(f64, f64)> {
    const EPS: f64 = 1e-14;
    let coeffs = bezier_coeffs(f, uniform);
    let mut ts: Vec<f64> = Vec::new();
    // As the current core's `addTimePointBezier`: whether the root is the
    // segment's end.
    let add = |t: f64, ind: usize, ts: &mut Vec<f64>, ignore_left: bool| -> bool {
        if t >= EPS {
            if t <= 1.0 - EPS {
                ts.push(ind as f64 + t);
            } else if t < 1.0 + EPS {
                ts.push(ind as f64 + 1.0);
                return true;
            }
        } else if t > -EPS && !ignore_left {
            ts.push(ind as f64);
        }
        false
    };
    let mut at_right = false;
    for (ind, c) in coeffs.iter().enumerate() {
        let (a, b, cc) = match kind {
            0 | 1 => {
                let cs = c[kind as usize];
                (3.0 * cs[3], 2.0 * cs[2], cs[1])
            }
            _ => {
                let [_, cx, bx, ax] = c[0];
                let [_, cy, by, ay] = c[1];
                (
                    3.0 * (bx * ay - by * ax),
                    3.0 * (cx * ay - cy * ax),
                    cx * by - cy * bx,
                )
            }
        };
        if a.abs() < EPS {
            at_right = add(-cc / b, ind, &mut ts, at_right);
        } else {
            let discrim = b * b - 4.0 * a * cc;
            if discrim == 0.0 {
                at_right = add(-b / (2.0 * a), ind, &mut ts, at_right);
            } else if discrim > 0.0 {
                let sqd = discrim.sqrt();
                let mut roots = [(-b - sqd) / (2.0 * a), (-b + sqd) / (2.0 * a)];
                if a < 0.0 {
                    roots.swap(0, 1);
                }
                let mut found = false;
                for t in roots {
                    if add(t, ind, &mut ts, at_right) {
                        found = true;
                    }
                }
                at_right = found;
            } else {
                at_right = false;
            }
        }
    }
    let eval = |t: f64| -> (f64, f64) {
        let ind = (t.floor() as usize).min(coeffs.len() - 1);
        let s = t - ind as f64;
        let v = |cs: [f64; 4]| cs[0] + s * (cs[1] + s * (cs[2] + s * cs[3]));
        (v(coeffs[ind][0]), v(coeffs[ind][1]))
    };
    ts.into_iter().map(eval).collect()
}

/// How a Bézier spline with segment coefficients `coeffs` is extrapolated
/// past its first segment's start (`forward` false) or its last's end,
/// in a graph with `[xmin, xmax, ymin, ymax]` (not finite outside one):
/// the mode (1 a line, 2 a parabola opening vertically, 3 horizontally)
/// and, per coordinate, the quadratic's coefficients in the parameter
/// past the end, as the current core's `extrapolateBackwardCoeffs` and
/// `extrapolateForwardCoeffs`: matching the end's curvature, its speed
/// raised where needed for it to leave the graph within as many
/// parameters as the spline spans. None for a spline of fewer than two
/// points.
fn bezier_extrapolation(
    coeffs: &[[[f64; 4]; 2]],
    forward: bool,
    bounds: &[f64],
) -> Option<(u8, [[f64; 3]; 2])> {
    let (seg, t_max) = match forward {
        false => (coeffs.first()?, coeffs.len() as f64),
        true => (coeffs.last()?, coeffs.len() as f64),
    };
    let [cx, cy] = *seg;
    let at = |c: [f64; 4]| match forward {
        false => (c[0], c[1], 2.0 * c[2]),
        true => (
            c[0] + c[1] + c[2] + c[3],
            c[1] + 2.0 * c[2] + 3.0 * c[3],
            2.0 * c[2] + 6.0 * c[3],
        ),
    };
    let (x0, xp0, xpp0) = at(cx);
    let (y0, yp0, ypp0) = at(cy);
    let d = xp0 * xp0 + yp0 * yp0;
    let fac = (yp0 * xpp0 - xp0 * ypp0) / (d * d);
    let scales = match bounds {
        [x0, x1, y0, y1] if bounds.iter().all(|b| b.is_finite()) => Some((x1 - x0, y1 - y0)),
        _ => None,
    };
    if fac.abs() < 1e-12 || xp0.abs() < 1e-12 || yp0.abs() < 1e-12 {
        // No curvature, or the tangent along an axis: a line.
        let (mut xp, mut yp) = (xp0, yp0);
        if let Some((xs, ys)) = scales {
            let min = (xs / t_max / xp.abs()).min(ys / t_max / yp.abs());
            if min > 1.0 {
                xp *= min;
                yp *= min;
            }
        }
        return Some((1, [[x0, xp, 0.0], [y0, yp, 0.0]]));
    }
    let d_tx = yp0 * fac;
    let d_ty = -xp0 * fac;
    // The speed needed to reach the edge along the parabola's open
    // direction: `alpha v^2 + beta v` reaching the graph's size.
    let min_speed = |d_t: f64, r: f64, r_factor: f64, size: f64| -> f64 {
        if d_t == 0.0 {
            return f64::INFINITY;
        }
        let alpha = d_t * r_factor / 2.0 * t_max * t_max;
        let beta = -r * t_max;
        let sr = (beta * beta + 4.0 * alpha.abs() * size).sqrt();
        (beta.abs() + sr) / (2.0 * alpha.abs())
    };
    let vertical = match forward {
        false => d_tx * xp0 > 0.0,
        true => d_tx * xp0 < 0.0,
    };
    if vertical {
        let r = d_tx / d_ty;
        let r_factor = (1.0 + r * r).powi(2);
        let mut xp = xp0;
        if let Some((xs, ys)) = scales {
            let min = (xs / t_max).min(min_speed(d_ty, r, r_factor, ys));
            if min > xp.abs() {
                xp *= min / xp.abs();
            }
        }
        let v = -xp * r;
        let a = d_ty * xp * xp * r_factor;
        Some((2, [[x0, xp, 0.0], [y0, v, a / 2.0]]))
    } else {
        let r = d_ty / d_tx;
        let r_factor = (1.0 + r * r).powi(2);
        let mut yp = yp0;
        if let Some((xs, ys)) = scales {
            let min = (ys / t_max).min(min_speed(d_tx, r, r_factor, xs));
            if min > yp.abs() {
                yp *= min / yp.abs();
            }
        }
        let v = -yp * r;
        let a = d_tx * yp * yp * r_factor;
        Some((3, [[x0, v, a / 2.0], [y0, yp, 0.0]]))
    }
}

/// Whether a flag cell says to extrapolate: nonzero, and not NaN.
fn extrapolates(flag: f64) -> bool {
    flag != 0.0 && !flag.is_nan()
}

/// Coordinate `coord` of a Bézier spline ([`SymKind::SampleBezier`]'s
/// inputs `f`) at `out.len()` evenly spaced parameters from 0 to `n - 1`,
/// or past an end it extrapolates (with `ends`, by its flags): on segment `i`, the cubic from
/// point `i` to point `i + 1` whose control points are each point plus its
/// control vector toward the other; past an end, its quadratic
/// ([`bezier_extrapolation`]).
fn sample_bezier(f: &[f64], coord: usize, uniform: bool, ends: bool, out: &mut [f64]) {
    let given = &f[1..f.len() - if ends { 6 } else { 0 }];
    let pts = bezier_points_given(given).len() / BEZIER_POINT_CELLS;
    let len = pts.saturating_sub(1) as f64;
    let flag = |k: usize| ends && extrapolates(f[f.len() - 6 + k]);
    let (lo, hi) = (
        if flag(0) { -len } else { 0.0 },
        if flag(1) { 2.0 * len } else { len },
    );
    let last = out.len().saturating_sub(1);
    let ts: Vec<f64> = (0..out.len())
        .map(|k| {
            if last == 0 {
                lo
            } else {
                lo + (hi - lo) * k as f64 / last as f64
            }
        })
        .collect();
    bezier_at(f, coord, uniform, ends, &ts, out);
}

/// Coordinate `coord` of a Bézier spline ([`SymKind::SampleBezier`]'s
/// inputs `f`) at the parameters `ts`, as [`sample_bezier`] reads them.
fn bezier_at(f: &[f64], coord: usize, uniform: bool, ends: bool, ts: &[f64], out: &mut [f64]) {
    let (f, bounds, ends) = match ends {
        false => (f, &[][..], 0),
        true => {
            let (f, tail) = f.split_at(f.len() - 6);
            let bits = u8::from(extrapolates(tail[0])) | (u8::from(extrapolates(tail[1])) << 1);
            (f, &tail[2..], bits)
        }
    };
    let pts = bezier_points_given(&f[1..]);
    let n = pts.len() / BEZIER_POINT_CELLS;
    if n == 0 {
        out.fill(f64::NAN);
        return;
    }
    let cv = bezier_control_vectors(f[0], uniform, pts);
    let x = |i: usize| pts[i * BEZIER_POINT_CELLS + coord];
    let len = (n - 1) as f64;
    let coeffs = if ends == 0 {
        Vec::new()
    } else {
        bezier_coeffs(f, uniform)
    };
    let backward = (ends & 1 != 0)
        .then(|| bezier_extrapolation(&coeffs, false, bounds))
        .flatten();
    let forward = (ends & 2 != 0)
        .then(|| bezier_extrapolation(&coeffs, true, bounds))
        .flatten();
    for (&t, o) in ts.iter().zip(out.iter_mut()) {
        if t < 0.0 {
            *o = match backward {
                Some((_, c)) => (c[coord][2] * t + c[coord][1]) * t + c[coord][0],
                None => f64::NAN,
            };
            continue;
        }
        if t > len
            && let Some((_, c)) = forward
        {
            let s = t - len;
            *o = (c[coord][2] * s + c[coord][1]) * s + c[coord][0];
            continue;
        }
        if t >= len {
            *o = x(n - 1);
            continue;
        }
        let i = t.floor() as usize;
        let s = t - i as f64;
        let (x1, x2) = (x(i), x(i + 1));
        let (t1, t2) = (3.0 * cv[i][1][coord], -3.0 * cv[i + 1][0][coord]);
        let c = [
            x1,
            t1,
            -3.0 * x1 + 3.0 * x2 - 2.0 * t1 - t2,
            2.0 * x1 - 2.0 * x2 + t1 + t2,
        ];
        *o = ((c[3] * s + c[2]) * s + c[1]) * s + c[0];
    }
}
