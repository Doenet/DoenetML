//! Which cells a renderer may request: the cells of the props each
//! component's definition marks `interactive`. The core accepts a request
//! only on one of these.

use super::*;

/// Interactive cells: which cells a renderer may request, and which a hold
/// refuses.
impl Built {
    /// One bit per cell, set for an interactive one. A cell several
    /// components share (a copy and its original) is interactive when any of
    /// them marks it.
    pub(crate) fn interactive_bits(&self) -> Vec<u64> {
        let mut bits = vec![0u64; self.cells.len().div_ceil(64)];
        for c in CompIdx::below(self.components.len()) {
            let component_type = self.component_type(c);
            let cells = self.comp_cells(c);
            for (pi, &cell) in cells.iter().enumerate() {
                if component_type.is_interactive_prop(cells.len(), pi) {
                    bits[cell.index() / 64] |= 1 << (cell.index() % 64);
                }
            }
        }
        bits
    }

    /// Every interactive cell, ascending, each once.
    pub fn interactive_cells(&self) -> Vec<CellIdx> {
        (CellIdx::below(self.cells.len()))
            .filter(|&c| self.is_interactive(c))
            .collect()
    }

    /// One bit per interactive cell whose inverse would write a value that
    /// reaches it along more than one path, where a request is refused.
    pub(crate) fn refused_bits(&self) -> Vec<u64> {
        let mut bits = vec![0u64; self.cells.len().div_ceil(64)];
        let held = self.program.holds.held_always(&self.cells, 0..self.n_const);
        let graph =
            crate::program::refuse::ProgramGraph::of(&self.program, self.essentials(), &held);
        let found = crate::program::refuse::analyze(&graph, &self.interactive_cells());
        for (cell, finding) in found {
            if let crate::program::refuse::Finding::Twice { .. } = finding {
                bits[cell.index() / 64] |= 1 << (cell.index() % 64);
            }
        }
        bits
    }

    /// Whether a request on `cell` is refused: its inverse would write a
    /// value that reaches it along more than one path.
    #[inline]
    pub fn is_refused(&self, cell: CellIdx) -> bool {
        self.refused
            .get(cell.index() / 64)
            .is_some_and(|w| w & (1 << (cell.index() % 64)) != 0)
    }

    /// Whether a renderer may request `cell`.
    #[inline]
    pub fn is_interactive(&self, cell: CellIdx) -> bool {
        self.interactive
            .get(cell.index() / 64)
            .is_some_and(|w| w & (1 << (cell.index() % 64)) != 0)
    }

    /// Whether `cell` is held now: a `fixed`, `fixLocation` or `fixAxes`
    /// flag that holds it is set, so a request on it is refused this tick
    /// (`compile/stages/plan/fix.rs`).
    #[inline]
    pub fn is_held(&self, cell: CellIdx) -> bool {
        self.program.holds.holds(cell, &self.cells)
    }
}
