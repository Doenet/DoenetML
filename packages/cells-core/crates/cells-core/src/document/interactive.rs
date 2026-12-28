//! Which cells a renderer may request: the cells of the props each
//! component's definition marks `interactive`. The core accepts a request
//! only on one of these.

use super::*;
use crate::order::InOrder as _;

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
    pub(crate) fn refused_bits(&self, engine: &crate::sym::Engine) -> Vec<u64> {
        let mut bits = vec![0u64; self.cells.len().div_ceil(64)];
        let held = self.program.holds.held_always(&self.cells, 0..self.n_const);
        let graph = crate::program::refuse::ProgramGraph::of(
            &self.program,
            self.essentials(),
            &held,
            engine,
        );
        let found = crate::program::refuse::analyze(&graph, &self.interactive_cells());
        for (cell, finding) in found {
            if let crate::program::refuse::Finding::Twice { .. } = finding {
                bits[cell.index() / 64] |= 1 << (cell.index() % 64);
            }
        }
        bits
    }

    /// Each interactive cell of a component whose `disabled` is not the
    /// constant 0, with that `disabled` cell, sorted by cell (ADR 0122).
    /// Not where it is drawn in a graph: moving it enters nothing in it
    /// (INHERITANCE-1.4), and `fixed`, `fixLocation` and `draggable` say
    /// whether it moves.
    pub(crate) fn disabled_inputs(&self) -> Vec<(CellIdx, CellIdx)> {
        let mut out = Vec::new();
        for c in CompIdx::below(self.components.len()) {
            let component_type = self.component_type(c);
            let cells = self.comp_cells(c);
            let Some(&flag) = component_type.stopped_by().and_then(|pi| cells.get(pi)) else {
                continue;
            };
            if flag.index() < self.n_const && self.cells[flag.index()] == 0.0 {
                continue;
            }
            let anchor = component_type.anchor_props().unwrap_or([usize::MAX; 2]);
            for (pi, &cell) in cells.iter().enumerate() {
                if component_type.is_interactive_prop(cells.len(), pi) && !anchor.contains(&pi) {
                    out.push((cell, flag));
                }
            }
        }
        out.order();
        out
    }

    /// Whether a reader's request on `cell` is refused because every
    /// component it is an input of is disabled (ADR 0122). A cell an
    /// enabled copy shares (`<mathInput extend="$mi"/>` of a disabled
    /// `mi`) takes the copy's entry.
    pub(crate) fn is_disabled(&self, cell: CellIdx) -> bool {
        let start = self.disabled_by.partition_point(|&(c, _)| c < cell);
        let owners = &self.disabled_by[start..];
        let owners = &owners[..owners.partition_point(|&(c, _)| c == cell)];
        if owners.is_empty() {
            return false;
        }
        // Every component the cell is interactive in: one not listed
        // above is never disabled.
        let mut n = 0;
        for c in CompIdx::below(self.components.len()) {
            let component_type = self.component_type(c);
            let cells = self.comp_cells(c);
            n += cells
                .iter()
                .enumerate()
                .filter(|&(pi, &x)| {
                    x == cell && component_type.is_interactive_prop(cells.len(), pi)
                })
                .count();
        }
        n == owners.len() && owners.iter().all(|&(_, flag)| self.flag_set(flag))
    }

    /// Whether component `c` is disabled: its `disabled` cell is set
    /// (ADR 0122), where that stops it ([`ComponentType::stopped_by`]). A
    /// consumer may write no prop of it then.
    pub fn comp_disabled(&self, c: CompIdx) -> bool {
        let cells = self.comp_cells(c);
        self.component_type(c)
            .stopped_by()
            .and_then(|pi| cells.get(pi))
            .is_some_and(|&flag| self.flag_set(flag))
    }

    /// Whether every request is of where `c` is drawn in a graph, which its
    /// being disabled doesn't hold.
    pub(crate) fn only_moves(&self, c: CompIdx, requests: &[super::Request]) -> bool {
        let cells = self.comp_cells(c);
        self.component_type(c).anchor_props().is_some_and(|at| {
            requests
                .iter()
                .all(|r| at.iter().any(|&pi| cells.get(pi) == Some(&r.cell)))
        })
    }

    /// Whether 0/1 cell `cell` is set: neither 0 nor missing.
    fn flag_set(&self, cell: CellIdx) -> bool {
        self.cells
            .get(cell.index())
            .is_some_and(|&v| v != 0.0 && !v.is_nan())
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
