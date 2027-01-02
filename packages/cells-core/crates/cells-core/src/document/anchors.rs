//! Where a value drawn at an anchor made from a math stays while the math
//! holds no point (graph.anchor, #3488).

use crate::Document;
use crate::index::CellIdx;
use crate::program::{Op, VecOp};

/// The last point an anchor made from a math was at, as its state is
/// named: its coordinates, `_lastAnchor0` and `_lastAnchor1`.
pub(crate) const LAST_ANCHOR: &str = "lastAnchor";

impl Document {
    /// Each coordinate kept of such an anchor, with the coordinate shown,
    /// which is the one kept while the math holds no point.
    fn kept_anchors(&self) -> &[(CellIdx, CellIdx)] {
        self.built.kept_anchors.get_or_init(|| {
            let essentials = self.essentials();
            let kept = |cell: CellIdx| {
                (cell.index().checked_sub(essentials.start))
                    .filter(|_| essentials.contains(&cell.index()))
                    .and_then(|k| self.structure.essential_keys.get(k))
                    .and_then(|&(key, prop)| self.loaded.keys.prop_key(key, prop))
                    .is_some_and(|name| name[1..].starts_with(LAST_ANCHOR))
            };
            (self.program.instrs.iter())
                .filter_map(|i| {
                    let Op::Vec(_, _, op, _) = i.op else {
                        return None;
                    };
                    if self.program.vecs[op.index()] != (VecOp::Choose { n: 2 }) {
                        return None;
                    }
                    let last = i.op.inputs(&self.program.operands).last()?;
                    let Op::ReadOnly(last) =
                        self.program.instrs[self.program.producer_of(last)?.index()].op
                    else {
                        return None;
                    };
                    kept(last).then_some((last, i.out))
                })
                .collect()
        })
    }

    /// The writes a tick adds to `writes`: to each anchor's kept point the
    /// one it is at, before the tick changes the math it is made from.
    pub(super) fn keep_anchors(&self, writes: &mut Vec<(CellIdx, f64)>) {
        for &(kept, shown) in self.kept_anchors() {
            let now = self.cells[shown.index()];
            if self.cells[kept.index()].to_bits() != now.to_bits()
                && !writes.iter().any(|&(c, _)| c == kept)
            {
                writes.push((kept, now));
            }
        }
    }
}
