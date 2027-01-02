//! A copy with state is made when it is first shown (ADR 0056, decisions 5
//! and 6): a build seeds every copy, and one in a case that is closed when
//! it is built takes its referent's state again when the case first
//! opens, in a follow-up of the tick that opened it. Saved state holds
//! which copies are made, and a made copy's snapshot where it differs from
//! its source.

use crate::fx::HashSet;
use std::sync::Arc;

use super::{Built, CellIdx, CompIdx, Document};
use crate::build::ScopeId;
use crate::compile::ir::ElemKey;
use crate::tick::TickOutcome;

/// How many times one make may go on to the copies the last ones show, or
/// that copy them: a bound, not a count any document reaches.
const MAX_MAKES: u32 = 8;

/// A copy with state as one build made it.
pub(super) struct CopyMade {
    pub(super) comp: CompIdx,
    /// What saved state and the session name it by.
    pub(super) key: (ScopeId, ElemKey),
    /// Its seeded cells, each with the cell it takes its value from.
    pub(super) seeds: Vec<(CellIdx, CellIdx)>,
}

impl Built {
    /// Every copy with state, in component order.
    pub(super) fn copies_made(&self) -> Vec<CopyMade> {
        let mut out: Vec<CopyMade> = Vec::new();
        for &(comp, cell, source) in &self.structure.copy_seeds {
            match out.last_mut() {
                Some(last) if last.comp == comp => last.seeds.push((cell, source)),
                _ => {
                    let i = cell.index() - self.n_const;
                    let key = (
                        self.structure.essential_slots[i].0,
                        self.structure.essential_keys[i].0,
                    );
                    out.push(CopyMade {
                        comp,
                        key,
                        seeds: vec![(cell, source)],
                    });
                }
            }
        }
        // One seeded from another of its own (`ScopeConst::SeedOr`) takes
        // what that one takes.
        for copy in &mut out {
            for k in 0..copy.seeds.len() {
                let own = (copy.seeds.iter()).find(|&&(cell, _)| cell == copy.seeds[k].1);
                if let Some(&(_, source)) = own {
                    copy.seeds[k].1 = source;
                }
            }
        }
        out
    }

    /// Whether component `c` is shown: every case around it is active.
    pub(super) fn shown(&self, c: CompIdx) -> bool {
        self.gates_around(c)
            .all(|gate| self.cells[gate.index()] == 1.0)
    }

    /// The gate cell of each case around `c`, from the nearest.
    pub(crate) fn gates_around(&self, c: CompIdx) -> impl Iterator<Item = CellIdx> + '_ {
        std::iter::successors(self.parent(c), |&p| self.parent(p)).filter_map(|p| {
            let active = self.component_type(p).gate_prop()?;
            Some(self.comp_cells(p)[active])
        })
    }
}

impl Document {
    /// Whether copy `c` is shown, for making it, or what a button acts on: no case around it is
    /// closed. A case whose gate nothing reads, of a conditional a copy
    /// holds and shows nowhere (`hold_case`), has no value, and closes
    /// nothing: that conditional shows the case it holds through the
    /// copy, which makes it (COPIES-1.1, #3840).
    pub(super) fn shown_to_copy(&self, c: CompIdx) -> bool {
        let mut at = self.parent(c);
        while let Some(p) = at {
            if let Some(active) = self.component_type(p).gate_prop() {
                let v = self.cells[self.comp_cells(p)[active].index()];
                if v != 1.0 && !v.is_nan() {
                    return false;
                }
            }
            at = self.parent(p);
        }
        true
    }

    /// Make every copy with state that is shown and not made: each seeded
    /// cell takes its source's value as it is now, written directly as a
    /// restore writes, and the copy is made (ADR 0056, decision 5). One
    /// follow-up, whatever it makes, folded into `out`; nothing when no
    /// copy is to be made. It goes on with the copies those show, and with
    /// those that copy them.
    pub(super) fn make_shown_copies(&mut self, out: &mut TickOutcome) {
        if self.structure.copy_seeds.is_empty() {
            return;
        }
        let mut followed = false;
        for _ in 0..MAX_MAKES {
            let Some((writes, _)) = self.copy_writes(|_, _| false) else {
                return;
            };
            if !followed {
                out.follow_ups += 1;
                followed = true;
            }
            self.write_seeds(writes, out);
        }
    }

    /// The writes that make every shown copy not yet made, which are now
    /// made, and of a made copy those `reseed` allows, and whether any was
    /// not yet made; `None` when no copy is to be made. A copy of one that
    /// is itself to be made waits for it.
    fn copy_writes(
        &mut self,
        mut reseed: impl FnMut(&Self, CellIdx) -> bool,
    ) -> Option<(Vec<(CellIdx, f64)>, bool)> {
        let mut writes = Vec::new();
        let made = self.session.made.clone();
        let mut newly = Vec::new();
        let copies = self.copies_made();
        let unmade: Vec<bool> = copies
            .iter()
            .map(|c| !made.contains(&c.key) && self.shown_to_copy(c.comp))
            .collect();
        let pending: HashSet<CellIdx> = copies
            .iter()
            .zip(&unmade)
            .filter(|(_, unmade)| **unmade)
            .flat_map(|(c, _)| c.seeds.iter().map(|&(cell, _)| cell))
            .collect();
        for (copy, unmade) in copies.into_iter().zip(unmade) {
            let is_made = !unmade;
            if is_made && !made.contains(&copy.key)
                || unmade && copy.seeds.iter().any(|(_, from)| pending.contains(from))
            {
                continue;
            }
            for &(cell, source) in &copy.seeds {
                if !is_made || reseed(self, cell) {
                    writes.push((cell, self.cells[source.index()]));
                    // How its number is written too (`pi`), or not any more.
                    let exact = &mut self.built.sym.exact;
                    match exact.get(&source).copied() {
                        Some(h) => exact.insert(cell, h),
                        None => exact.remove(&cell),
                    };
                }
            }
            if !is_made {
                newly.push(copy.key);
            }
        }
        if newly.is_empty() && writes.is_empty() {
            return None;
        }
        let any = !newly.is_empty();
        if any {
            Arc::make_mut(&mut self.session.made).extend(newly);
        }
        Some((writes, any))
    }

    /// Write `writes` to their essential cells, recompute, and rebuild if
    /// the structure moved: whether any value changed.
    fn write_seeds(&mut self, mut writes: Vec<(CellIdx, f64)>, out: &mut TickOutcome) -> bool {
        // A copy of typed text holds it interned (`program::Typed`).
        let essentials = self.essentials();
        self.settle_typed(&mut writes, &essentials);
        let mut changed = Vec::new();
        for (cell, value) in writes {
            let old = self.built.cells[cell.index()];
            // Two NaNs differ as a blank and no number do (#4477).
            if value != old && value.to_bits() != old.to_bits() {
                self.built.cells[cell.index()] = value;
                changed.push(cell);
            }
        }
        if changed.is_empty() {
            return false;
        }
        let seen: HashSet<CellIdx> = out.changed.iter().copied().collect();
        out.changed
            .extend(changed.iter().copied().filter(|c| !seen.contains(c)));
        self.recompute();
        if self.structure_settled() {
            return true;
        }
        match self.rebuild() {
            Ok(passes) => {
                out.rebuilt = true;
                out.rebuild_passes += passes;
                out.changed.clear();
                true
            }
            Err(e) => {
                self.refuse(out, &e, &[]);
                false
            }
        }
    }

    /// After saved state is restored (ADR 0056, decision 6): a copy made
    /// before the reload takes again, from its source as restored, each
    /// seeded value the state did not hold, and every copy shown and not
    /// made is made.
    pub(super) fn reseed_restored_copies(&mut self) {
        if self.structure.copy_seeds.is_empty() {
            return;
        }
        for _ in 0..MAX_MAKES {
            let touched = self.session.touched.clone();
            let writes = self.copy_writes(|doc, cell| {
                let at = doc.structure.essential_slots[cell.index() - doc.n_const];
                !touched.contains(&at)
            });
            let Some((writes, any)) = writes else { return };
            let mut out = TickOutcome::default();
            if !self.write_seeds(writes, &mut out) && !any {
                return;
            }
        }
    }

    /// Whether the copy with state made at `key` is made.
    pub(super) fn copy_is_made(&self, key: (ScopeId, ElemKey)) -> bool {
        self.session.made.contains(&key)
    }
}
