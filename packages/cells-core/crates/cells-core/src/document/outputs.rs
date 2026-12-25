//! Which cells leave the core: the props a renderer reads, of the
//! components that are rendered, and the scores a grader reads. And which
//! cells the document computes: the live ones, which those outputs and the
//! core itself read.

use super::*;

/// Outputs: which cells leave the core (rendered props, scores) and which the
/// document computes (the live ones).
impl super::Document {
    /// Whether the load keeps `cell`'s value: always, or where it is live
    /// for a load that leaves out what nothing reads
    /// ([`LoadOptions::prune`](crate::LoadOptions::prune)). So a reader that takes what stands for a
    /// value not kept shows a difference between the two loads where it
    /// stands for another (`testing::views_agree`).
    pub(crate) fn keeps(&self, cell: CellIdx) -> bool {
        self.is_live(cell)
            || self
                .loaded
                .compiled
                .as_ref()
                .is_some_and(|c| !c.plans.prune)
    }
}

impl Built {
    /// Per component, whether it is rendered: the document is, and a
    /// component is when its parent is and its type's rule allows it
    /// where it is, `InGraph` only with a `<graph>` above it.
    pub fn rendered_components(&self) -> Vec<bool> {
        self.components.placement(self.root).0
    }

    /// One bit per cell, set for an output: a rendered prop of a rendered
    /// component, or a score of any component. A cell several components
    /// share (a copy and its original) is an output when any of them
    /// makes it one. A rendered prop that heads a run of cells (a curve's
    /// samples) makes every cell of the run an output, when the prop its
    /// type names for it says the run is there.
    fn output_bits(&self) -> Vec<u64> {
        let (rendered, _, as_value) = self.components.placement(self.root);
        let mut bits = vec![0u64; self.cells.len().div_ceil(64)];
        for c in CompIdx::below(self.components.len()) {
            let component_type = self.component_type(c);
            let cells = self.comp_cells(c);
            for (pi, &cell) in cells.iter().enumerate() {
                let is_rendered = (rendered[c.index()]
                    && component_type.is_rendered_prop(cells.len(), pi))
                    || (as_value[c.index()] && component_type.is_value_prop(pi));
                if !is_rendered && !component_type.is_score_prop(pi) {
                    continue;
                }
                let has_run = component_type
                    .prop_span_when(pi)
                    .is_some_and(|w| cells.get(w).is_some_and(|&w| self.cells[w.index()] != 0.0));
                let span = if is_rendered && has_run {
                    component_type.prop_span(pi)
                } else {
                    1
                };
                for i in cell.index()..cell.index() + span {
                    bits[i / 64] |= 1 << (i % 64);
                }
            }
        }
        bits
    }

    /// Every output cell, ascending, each once.
    pub fn output_cells(&self) -> Vec<CellIdx> {
        let bits = self.output_bits();
        (CellIdx::below(self.cells.len()))
            .filter(|&c| bits[c.index() / 64] & (1 << (c.index() % 64)) != 0)
            .collect()
    }

    /// Whether the document computes `cell`: some output, or the core
    /// itself, reads it. Without [`LoadOptions::prune`], every cell is computed
    /// and this says which are needed.
    #[inline]
    pub fn is_live(&self, cell: CellIdx) -> bool {
        bit(&self.live.cells, cell)
    }

    /// Every live cell, ascending.
    pub fn live_cells(&self) -> Vec<CellIdx> {
        (CellIdx::below(self.cells.len()))
            .filter(|&c| self.is_live(c))
            .collect()
    }

    /// Every cell this build's own walk finds live, whatever the compile's
    /// record says: what the record is checked against.
    #[cfg(feature = "slot-records")]
    pub fn live_cells_walked(&self) -> Vec<CellIdx> {
        CellIdx::below(self.cells.len())
            .filter(|&c| bit(&self.live.walked, c))
            .collect()
    }
}

fn bit(bits: &[u64], cell: CellIdx) -> bool {
    bits.get(cell.index() / 64)
        .is_some_and(|w| w & (1 << (cell.index() % 64)) != 0)
}
