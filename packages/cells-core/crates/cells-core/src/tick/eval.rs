//! Recompute strategies ([`Recompute`]): how a tick, given the essential
//! cells it wrote, computes the derived cells and finds which changed.
//! Both take the changed cells as seeds and append the derived cells whose
//! value changed, and both give the same values; they differ only in how
//! much work they do.

use crate::index::CellIdx;
use crate::program::{InstrIdx, Program, SymRun};

/// The tables for walking only the downstream closure of the seeds, in
/// schedule order, by a bitset over schedule positions.
#[derive(Debug, Clone)]
pub struct DirtyClosure {
    /// `dependents[dep_start[cell]..dep_start[cell + 1]]` = schedule
    /// positions of instructions reading `cell`, ascending, in
    /// compressed-sparse-row form.
    dep_start: Vec<u32>,
    dependents: Vec<InstrIdx>,
    /// One bit per schedule position; all clear between ticks.
    dirty: Vec<u64>,
}

impl DirtyClosure {
    /// The tables for `program` over `n_cells` cells, with nothing marked dirty.
    #[allow(
        clippy::indexing_slicing,
        reason = "`program` is built over `n_cells` cells: every input is below it"
    )]
    pub fn new(program: &Program, n_cells: usize) -> Self {
        let mut dep_start = vec![0u32; n_cells + 1];
        for ins in &program.instrs {
            for input in ins.op.inputs(&program.operands) {
                dep_start[input.index() + 1] += 1;
            }
        }
        for c in 0..n_cells {
            dep_start[c + 1] += dep_start[c];
        }
        let mut fill = dep_start.clone();
        let mut dependents = vec![InstrIdx::NONE; dep_start[n_cells] as usize];
        for (i, ins) in program.instrs.iter().enumerate() {
            for input in ins.op.inputs(&program.operands) {
                dependents[fill[input.index()] as usize] = InstrIdx::from_index(i);
                fill[input.index()] += 1;
            }
        }
        DirtyClosure {
            dep_start,
            dependents,
            dirty: vec![0; program.len().div_ceil(64)],
        }
    }

    /// Mark the readers of `cell`. Readers in word `w` go into `bits`, the
    /// word being scanned; `hi` is raised to the highest word marked in
    /// `dirty`.
    #[inline(always)]
    #[allow(
        clippy::indexing_slicing,
        reason = "`cell` is a cell of the program (`recompute`), and `dep_start` and `dirty` cover its cells and instructions"
    )]
    fn mark_dependents(&mut self, cell: CellIdx, w: usize, bits: &mut u64, hi: &mut usize) {
        let (s, e) = (
            self.dep_start[cell.index()] as usize,
            self.dep_start[cell.index() + 1] as usize,
        );
        for &i in &self.dependents[s..e] {
            let dw = i.index() / 64;
            let bit = 1u64 << (i.index() % 64);
            if dw == w {
                *bits |= bit;
            } else {
                self.dirty[dw] |= bit;
                *hi = (*hi).max(dw);
            }
        }
    }
}

/// How a document recomputes after a tick's writes: a setting, which a
/// rebuild keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Recompute {
    /// Every instruction in schedule order, ignoring the seeds.
    Full,
    /// The closure of what changed.
    #[default]
    DirtyClosure,
}

impl Recompute {
    /// The strategy called `name`: "full" or "dirty-closure".
    pub fn named(name: &str) -> Option<Recompute> {
        match name {
            "full" => Some(Recompute::Full),
            "dirty-closure" => Some(Recompute::DirtyClosure),
            _ => None,
        }
    }

    /// The name [`Recompute::named`] reads: "full" or "dirty-closure".
    pub fn name(self) -> &'static str {
        match self {
            Recompute::Full => "full",
            Recompute::DirtyClosure => "dirty-closure",
        }
    }
}

impl DirtyClosure {
    /// Recompute what is downstream of the cells in `changed`, the
    /// essential cells written this tick, appending the derived cells whose
    /// value changed.
    #[allow(
        clippy::indexing_slicing,
        reason = "`changed` holds cells the tick's entry checked (`document/request.rs`) and cells the program wrote; a dirty bit is an instruction's position"
    )]
    pub fn recompute(
        &mut self,
        program: &Program,
        sym: &mut SymRun,
        cells: &mut [f64],
        changed: &mut Vec<CellIdx>,
    ) {
        let mut lo = usize::MAX;
        let mut hi = 0;
        for &c in changed.iter() {
            if let Some(&first) = self
                .dependents
                .get(self.dep_start[c.index()] as usize..self.dep_start[c.index() + 1] as usize)
                .and_then(|d| d.first())
            {
                lo = lo.min(first.index() / 64);
            }
            // No word is being scanned yet: every mark lands in `dirty`.
            self.mark_dependents(c, usize::MAX, &mut 0, &mut hi);
        }
        if lo == usize::MAX {
            return;
        }
        let mut w = lo;
        while w <= hi {
            let mut bits = std::mem::take(&mut self.dirty[w]);
            while bits != 0 {
                let b = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let ins = &program.instrs[w * 64 + b];
                let before = changed.len();
                program.step(ins, sym, cells, Some(changed));
                if program.has_exact(ins, sym.state) {
                    program.carry_exact(ins, sym, cells, Some(changed));
                }
                for &c in &changed[before..] {
                    // Readers come later in the schedule: above bit `b`, or in a later word.
                    self.mark_dependents(c, w, &mut bits, &mut hi);
                }
            }
            w += 1;
        }
    }
}
