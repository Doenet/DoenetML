//! An answer's `justSubmitted`, as the current core keeps it (ADR 0097, as
//! amended): set by a submit, and cleared by any tick that changes what
//! its credit depends on, until the next submit.

use super::{CellIdx, CompIdx, Document};
use crate::components::Scored;

/// One answer's `justSubmitted` cell and the essential cells its credit
/// depends on: those its credit reads, through any computation, and those
/// its live responses read, but not the copies its submit takes.
#[derive(Debug, Clone)]
pub(crate) struct Watch {
    /// Its `justSubmitted`, an essential cell its submit sets to 1.
    just: CellIdx,
    /// What its credit depends on, sorted.
    cells: Vec<CellIdx>,
}

impl Document {
    /// Each answer's [`Watch`], made on first use in a build.
    fn watches(&self) -> &[Watch] {
        self.built.watches.get_or_init(|| {
            CompIdx::below(self.n_components())
                .filter_map(|c| self.watch(c))
                .collect()
        })
    }

    /// The [`Watch`] of `c` when it is an answer: a scored item that
    /// submits.
    fn watch(&self, c: CompIdx) -> Option<Watch> {
        let ty = self.component_type(c);
        ty.def().submit?;
        let Some(Scored::Item {
            credit,
            just_submitted,
            ..
        }) = ty.scored()
        else {
            return None;
        };
        let cells = self.comp_cells(c);
        let just = cells[just_submitted];
        let mut pairs = self.answer_responses(c);
        // A list response's entries, each a live cell and its submitted
        // copy (ADR 0077, amended).
        if let Some((live, submitted)) = self.list_response(c) {
            pairs.extend(live.into_iter().zip(submitted));
        }
        let submitted: Vec<CellIdx> = pairs.iter().map(|&(_, s)| s).collect();
        let essentials = self.essentials();
        let mut seen = vec![false; self.cells.len()];
        let mut todo: Vec<CellIdx> = vec![cells[credit]];
        todo.extend(pairs.iter().map(|&(live, _)| live));
        let mut out = Vec::new();
        while let Some(cell) = todo.pop() {
            if std::mem::replace(&mut seen[cell.index()], true) {
                continue;
            }
            if essentials.contains(&cell.index()) {
                if cell != just && !submitted.contains(&cell) {
                    out.push(cell);
                }
                continue;
            }
            todo.extend(self.program.needs(cell).inputs());
        }
        out.sort_unstable();
        Some(Watch { just, cells: out })
    }

    /// The writes a tick adds to `writes`: 0 to each answer's
    /// `justSubmitted` that is 1 while the tick changes an essential cell
    /// its credit depends on, unless the tick sets it itself (its submit).
    pub(super) fn clear_just_submitted(&self, writes: &mut Vec<(CellIdx, f64)>) {
        let changed: Vec<CellIdx> = writes
            .iter()
            .filter(|&&(cell, value)| {
                let old = self.cells[cell.index()];
                value != old && !(value.is_nan() && old.is_nan())
            })
            .map(|&(cell, _)| cell)
            .collect();
        if changed.is_empty() {
            return;
        }
        let mut clears = Vec::new();
        for w in self.watches() {
            if self.cells[w.just.index()] != 1.0 || writes.iter().any(|&(c, _)| c == w.just) {
                continue;
            }
            if changed.iter().any(|c| w.cells.binary_search(c).is_ok()) {
                clears.push((w.just, 0.0));
            }
        }
        writes.extend(clears);
    }
}
