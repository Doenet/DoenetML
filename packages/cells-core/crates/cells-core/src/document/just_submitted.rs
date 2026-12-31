//! An answer's `justSubmitted`, as the current core keeps it (ADR 0097, as
//! amended): set by a submit, and cleared by any tick that changes what
//! its credit depends on, until the next submit.

use std::sync::Arc;

use super::{CellIdx, Child, CompIdx, Document};
use crate::components::{ResponseKind, Scored};
use crate::fx::HashMap;
use crate::order::InOrder as _;

/// One answer's `justSubmitted` cell and the essential cells its credit
/// depends on: those its credit reads, through any computation, and those
/// the live responses it credits read, but not the copies its submit
/// takes; and the edit being typed in each input whose value is one of
/// those. A response its credit reads only to say whether anything was
/// entered clears it where that changes (answer.just-submitted, #3737).
#[derive(Debug, Clone)]
pub(crate) struct Watch {
    /// The answer.
    comp: CompIdx,
    /// Its `justSubmitted`, an essential cell its submit sets to 1.
    just: CellIdx,
    /// What its credit may depend on, whatever the cells hold, sorted.
    cells: Vec<CellIdx>,
    /// Its `numSubmissions`, `credit` and `creditLive`: a tick that counts
    /// a submission records the credit it then earns (#3009).
    store: Option<(CellIdx, CellIdx, CellIdx)>,
    /// Its awards' `fractionSatisfied`, `creditAchieved` and `awarded`,
    /// each with what a submission now would leave it: recorded with the
    /// credit (tags/answer.md).
    award_stores: Vec<(CellIdx, CellIdx)>,
    /// Its responses, each its live cell, the copy a submit took and
    /// whether it is a choice's place, where its credit reads one of them
    /// only through whether anything was entered; else none.
    entered: Vec<(CellIdx, CellIdx, bool)>,
    /// Which of its responses its credit may read, whatever the cells hold.
    read: Vec<bool>,
    /// How many cells it reads for all that: a list with more or fewer
    /// entries, a repeat's among them, is another number.
    reads: usize,
}

impl Document {
    /// Each answer's [`Watch`], made on first use in a build.
    fn watches(&self) -> &[Watch] {
        self.built.watches.get_or_init(|| {
            let edits = self.edits();
            CompIdx::below(self.n_components())
                .filter_map(|c| self.watch(c, &edits, None))
                .collect()
        })
    }

    /// The essential cells of each input that has an edit being typed in
    /// it (`immediateEdit`), each with that edit's cell and the LaTeX
    /// typed (`typedLatex`), sorted by the first: what an answer's credit may read of the input (its value, a
    /// math input's expression).
    fn edits(&self) -> Vec<(CellIdx, CellIdx)> {
        let essentials = self.essentials();
        let mut out = Vec::new();
        for k in CompIdx::below(self.n_components()) {
            let ty = self.component_type(k);
            let cells = self.comp_cells(k);
            let Some(&edit) = ty.prop_index("immediateEdit").and_then(|pi| cells.get(pi)) else {
                continue;
            };
            if !essentials.contains(&edit.index()) {
                continue;
            }
            // The LaTeX typed too: any change to it, though it parses to
            // what was submitted (`x+y\ ` after `x+y`), makes the answer
            // not just submitted, as the current core does (CORE-REQUESTS
            // row 41, #5165).
            let typed = ty
                .prop_index("typedLatex")
                .and_then(|pi| cells.get(pi))
                .copied()
                .filter(|t| essentials.contains(&t.index()));
            for &cell in cells {
                if cell == edit || Some(cell) == typed || !essentials.contains(&cell.index()) {
                    continue;
                }
                out.push((cell, edit));
                out.extend(typed.map(|t| (cell, t)));
            }
        }
        out.order();
        out
    }

    /// The [`Watch`] of `c` when it is an answer: a scored item that
    /// submits. `edits` are the inputs' edits ([`Self::edits`]). Given
    /// `now`, the `read` of its watch, its `cells` are only those its
    /// credit depends on while the cells hold what they do: not what is
    /// behind the branches a choice among several does not pick.
    fn watch(
        &self,
        c: CompIdx,
        edits: &[(CellIdx, CellIdx)],
        now: Option<&[bool]>,
    ) -> Option<Watch> {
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
        // An answer that reads another's (one in an extend of a
        // `<conditionalContent>`) is submitted, and cleared, where the
        // other's is stored: a write here would show until a reload.
        if !self.is_essential(just) {
            return None;
        }
        let mut pairs = self.answer_responses(c);
        // A list response's entries, each a live cell and its submitted
        // copy (ADR 0077, amended).
        if let Some((live, submitted)) = self.list_response(c) {
            pairs.extend(live.into_iter().zip(submitted));
        }
        let essentials = self.essentials();
        let mut seen = vec![false; self.cells.len()];
        // Whether anything was entered, which its credit is multiplied by:
        // followed only where it isn't told apart.
        let entered = ty
            .prop_index("entered")
            .map(|pi| cells[pi])
            .filter(|&e| self.program.producer_of(e).is_some());
        if let Some(e) = entered {
            seen[e.index()] = true;
        }
        let mut out = Vec::new();
        let mut walk = |from: Vec<CellIdx>| {
            let mut todo = from;
            while let Some(cell) = todo.pop() {
                if std::mem::replace(&mut seen[cell.index()], true) {
                    continue;
                }
                let submitted = pairs.iter().any(|&(_, s)| s == cell);
                if essentials.contains(&cell.index()) {
                    if cell != just && !submitted {
                        out.push(cell);
                    }
                    continue;
                }
                let needs = self.program.needs(cell);
                if now.is_some() {
                    todo.extend(needs.live_inputs(&self.cells));
                } else {
                    todo.extend(needs.inputs());
                }
            }
            pairs
                .iter()
                .map(|&(_, s)| seen[s.index()])
                .collect::<Vec<bool>>()
        };
        // What its credit as submitted reads (`creditLive`, #3009), its
        // recorded `credit` reading nothing; then the live value of each
        // response read there. A hand-graded answer's credit reads none:
        // any response of its is what a person grades.
        let live = ty.prop_index("creditLive").unwrap_or(credit);
        let mut read = walk(vec![cells[live]]);
        let hand = ty
            .prop_index("handGraded")
            .is_some_and(|pi| self.cells[cells[pi].index()] == 1.0);
        if let Some(now) = now {
            // One behind a branch not picked may still change whether
            // anything is entered.
            read = now.to_vec();
        } else if ty.prop_index("entered").is_none() || hand || !self.has_award(c) {
            // An answer with no award grades nothing either: any change
            // to its response makes it not just submitted (#4824).
            read.fill(true);
        }
        walk(
            pairs
                .iter()
                .zip(&read)
                .filter(|&(_, &read)| read)
                .map(|(&(live, _), _)| live)
                .collect(),
        );
        // A choice's response is its place, 0 or missing where none is
        // chosen; any other's number (a boolean's, a count) is entered.
        let choice = self.children(c).any(|k| {
            matches!(k, Child::Component(k) if matches!(
                self.component_type(k).response(),
                Some(ResponseKind::Index(_))
            ))
        });
        let entered = if read.iter().all(|&read| read) {
            Vec::new()
        } else {
            let own = |s: CellIdx| cells.contains(&s);
            pairs
                .iter()
                .map(|&(live, s)| (live, s, choice && own(s)))
                .collect()
        };
        // The edit being typed in each input whose value it depends on,
        // not yet entered: the first keystroke after a submit makes it not
        // just submitted, as the current core's comparison of
        // `immediateValue` with what was submitted does.
        let typed: Vec<CellIdx> = out
            .iter()
            .flat_map(|v| {
                let at = edits.partition_point(|&(value, _)| value < *v);
                edits[at..]
                    .iter()
                    .take_while(|&&(value, _)| value == *v)
                    .map(|&(_, e)| e)
            })
            .collect();
        out.extend(typed);
        out.order();
        out.dedup();
        let store = match (ty.prop_index("numSubmissions"), ty.prop_index("creditLive")) {
            (Some(n), Some(l)) => Some((cells[n], cells[credit], cells[l])),
            _ => None,
        };
        let award_stores = self.award_stores(c);
        Some(Watch {
            comp: c,
            just,
            cells: out,
            store,
            award_stores,
            entered,
            read,
            reads: seen.iter().filter(|&&s| s).count(),
        })
    }

    /// Whether a response whose value `cell` holds is entered (ANSWERS-1.9):
    /// a math not wholly blank and, a list, with an entry; a text not all white
    /// space; a choice's place; any other value there is.
    fn is_entered(&self, cell: CellIdx, choice: bool) -> bool {
        use crate::program::ValueType;
        let v = self.submitted_value(cell);
        if v.is_nan() {
            return false;
        }
        match self.value_types[cell.index()] {
            ValueType::Math => {
                self.math
                    .engine
                    .list_count(crate::sym::Handle::from_value(v))
                    > 0
            }
            ValueType::Text => self.text_of(v).is_some_and(|s| !s.trim().is_empty()),
            ValueType::Number => !choice || v > 0.0,
        }
    }

    /// The writes that clear each answer's `justSubmitted` where whether
    /// anything is entered now is not what it was at its submission, once
    /// a tick has settled what is (answer.just-submitted).
    pub(super) fn entered_clears(&self) -> Vec<crate::Request> {
        self.watches()
            .iter()
            .filter(|w| !w.entered.is_empty() && self.cells[w.just.index()] == 1.0)
            .filter(|w| {
                let any = |cell: fn(&(CellIdx, CellIdx, bool)) -> CellIdx| {
                    w.entered.iter().any(|p| self.is_entered(cell(p), p.2))
                };
                any(|p| p.0) != any(|p| p.1)
            })
            .map(|w| crate::Request {
                cell: w.just,
                value: 0.0,
            })
            .collect()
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
            let on = |w: &Watch| changed.iter().any(|c| w.cells.binary_search(c).is_ok());
            // Then only where its credit depends on it now: a vertex a
            // cobweb does not grade can't change it.
            if on(w)
                && self
                    .watch(w.comp, &self.edits(), Some(&w.read))
                    .is_none_or(|w| on(&w))
            {
                clears.push((w.just, 0.0));
            }
        }
        writes.extend(clears);
    }

    /// Whether answer `c` has an award, among its descendants short of
    /// another answer.
    fn has_award(&self, c: CompIdx) -> bool {
        let kids = |k: CompIdx| {
            self.children(k).filter_map(|ch| match ch {
                Child::Component(k) => Some(k),
                Child::Text(_) => None,
            })
        };
        let mut todo: Vec<CompIdx> = kids(c).collect();
        while let Some(k) = todo.pop() {
            let ty = self.component_type(k);
            if ty.def().submit.is_some() {
                continue;
            }
            if ty.plays(crate::components::Role::Award) {
                return true;
            }
            todo.extend(kids(k));
        }
        false
    }

    /// The awards of answer `c`, among its descendants short of another
    /// answer: each recorded prop's cell and its live `…IfSubmit` one.
    fn award_stores(&self, c: CompIdx) -> Vec<(CellIdx, CellIdx)> {
        const RECORDED: [(&str, &str); 3] = [
            ("fractionSatisfied", "fractionSatisfiedIfSubmit"),
            ("creditAchieved", "creditAchievedIfSubmit"),
            ("awarded", "awardedIfSubmit"),
        ];
        let mut out = Vec::new();
        let mut todo: Vec<CompIdx> = self
            .children(c)
            .filter_map(|ch| match ch {
                Child::Component(k) => Some(k),
                Child::Text(_) => None,
            })
            .collect();
        while let Some(k) = todo.pop() {
            let ty = self.component_type(k);
            if ty.def().submit.is_some() {
                continue;
            }
            if ty.plays(crate::components::Role::Award) {
                let cells = self.comp_cells(k);
                for (kept, live) in RECORDED {
                    if let (Some(a), Some(b)) = (ty.prop_index(kept), ty.prop_index(live))
                        && self.is_essential(cells[a])
                    {
                        out.push((cells[a], cells[b]));
                    }
                }
            }
            todo.extend(self.children(k).filter_map(|ch| match ch {
                Child::Component(k) => Some(k),
                Child::Text(_) => None,
            }));
        }
        out
    }

    /// Note, in the session, which answers were just submitted before the
    /// rebuild about to be made and which the tick, having changed
    /// `changed`, submits: a rebuild numbers the cells anew, and
    /// [`Self::credit_stores`] tells the two apart by this.
    pub(super) fn note_submitted(&mut self, changed: &[CellIdx]) {
        let at = |cell: CellIdx| {
            (cell.index().checked_sub(self.essentials().start))
                .and_then(|k| self.built.structure.essential_slots.get(k))
                .copied()
        };
        let noted: HashMap<_, _> = self
            .watches()
            .iter()
            .filter(|w| self.cells[w.just.index()] == 1.0)
            .filter_map(|w| {
                let now = w.store.is_some_and(|(num, ..)| changed.contains(&num));
                Some((at(w.just)?, (!now).then_some(w.reads)))
            })
            .collect();
        self.session.submitted = Arc::new(noted);
    }

    /// The writes that record each answer's credit as a submission in
    /// `changed` (its `numSubmissions` counted) left it (#3009): its
    /// `credit` set to what `creditLive` is now. The credit is decided at
    /// the submission, and nothing else changes it. After a rebuild, whose
    /// cells are new, the answers the tick submitted are those the session
    /// noted ([`Self::note_submitted`]); one submitted before is no longer
    /// just submitted where the rebuild changed what its credit reads
    /// (answer.just-submitted), which keeps the credit it has.
    pub(super) fn credit_stores(
        &mut self,
        changed: &[CellIdx],
        rebuilt: bool,
    ) -> Vec<crate::Request> {
        let noted = std::mem::take(&mut self.session.submitted);
        if rebuilt && noted.is_empty() {
            return Vec::new();
        }
        let start = self.essentials().start;
        let mut out = Vec::new();
        // Most ticks submit nothing (a drag, a keystroke): no answer, or
        // none of their counts among the cells changed, writes nothing.
        for w in self.watches() {
            let Some((num, credit, live)) = w.store else {
                continue;
            };
            let value = self.cells[live.index()];
            let value = if value.is_nan() { 0.0 } else { value };
            let differs = self.cells[credit.index()] != value;
            let submitted = if rebuilt {
                let note = (w.just.index().checked_sub(start))
                    .and_then(|k| self.built.structure.essential_slots.get(k))
                    .and_then(|at| noted.get(at));
                if let Some(&Some(reads)) = note
                    && (reads != w.reads || differs)
                {
                    out.push(crate::Request {
                        cell: w.just,
                        value: 0.0,
                    });
                }
                note == Some(&None)
            } else {
                changed.contains(&num)
            };
            if submitted && differs {
                out.push(crate::Request {
                    cell: credit,
                    value,
                });
            }
            if submitted {
                for &(kept, live) in &w.award_stores {
                    let value = self.cells[live.index()];
                    let value = if value.is_nan() { 0.0 } else { value };
                    if self.cells[kept.index()] != value {
                        out.push(crate::Request { cell: kept, value });
                    }
                }
            }
        }
        out
    }
}
