//! Orientation: a binary scalar operator's inverse writes its first input,
//! so the input whose sources include state should be first. Before the
//! writable walk, every binary operator lowered from the author's math
//! whose second input leads to state and whose first does not is turned
//! round: `Add`, `Mul`, `Min` and `Max` swap their inputs, `Sub` becomes
//! `RSub` and `Div` becomes `RDiv` with theirs swapped, so the operator
//! computes the same value and a request writes the input that leads
//! somewhere. An input *leads to state* when the writable walk from it
//! reaches a value slot no constant flag holds.
//!
//! A sum, a difference, a product or a quotient both of whose inputs lead
//! to state becomes `AddBoth`, `SubBoth`, `MulBoth` or `DivBoth`, whose
//! inverse drops: it doesn't run backward (ADR 0026, amended).
//! An operator *changes* with the values it reads, whether or not a
//! request can be written through it: in `$a + $b + $c`, `$a^2 + $c` or
//! `$s + $c` with `$s` a sum over a repeat, `$c` isn't the one changeable
//! value.
//!
//! A component's own table keeps its operators as written. Operators are
//! oriented from their inputs up, by a depth-first walk from the author's
//! operators.

use super::*;

/// What orientation knows of a cell.
#[derive(Clone, Copy, Default)]
struct Leads {
    /// A request on it reaches state.
    written: bool,
    /// It is a changeable value to a formula that reads it: a request on it
    /// reaches state, or would past the author's operators that have no
    /// inverse (`$a^2`, `$a + $b`), or it is computed from a value.
    changes: bool,
    /// It is a value ([`ComponentType::is_changeable_value`]) no constant
    /// flag holds, or computed from one (`sum($r)`), not a parameter (a
    /// sequence's `from`).
    value: bool,
    /// It is a value a constant flag holds (an entry of a fixed list), or
    /// one picked among such: a constant, whatever picks it.
    fixed: bool,
}

/// Orientation: a binary operator lowered from the author's math turned round
/// so its inverse writes the input that leads to state. Run by define, before
/// the writable walk.
impl SlotCells {
    /// Orient every binary operator lowered from the author's math. Runs
    /// before the walks, which read the orientation.
    pub(in crate::build) fn orient(&self, x: &mut Expanded<'_>) {
        if x.author_ops.is_empty() {
            return;
        }
        let n = x.sources.len();
        let mut author = vec![false; n];
        for &s in &x.author_ops {
            author[s.index()] = true;
        }
        let mut values = vec![false; n];
        for c in CompIdx::below(x.components.component_type.len()) {
            let ty = x.components.component_type[c.index()];
            let np = x.slots().n_public(c);
            for pi in (0..np).filter(|&pi| ty.is_changeable_value(np, pi)) {
                values[x.slots().slot(c, pi).index()] = true;
            }
        }
        const NEW: u8 = 0;
        const OPEN: u8 = 1;
        const DONE: u8 = 2;
        let mut state = vec![NEW; n];
        let mut leads = vec![Leads::default(); n];
        // (cell, whether what it needs was pushed)
        let mut stack: Vec<(SlotId, bool)> = Vec::new();
        for k in 0..x.author_ops.len() {
            let first = self.cell_of(x.author_ops[k]);
            if state[first.index()] != NEW {
                continue;
            }
            stack.push((first, false));
            while let Some((cell, expanded)) = stack.pop() {
                let i = cell.index();
                if expanded {
                    leads[i] = self.orient_source(x, self.def(cell), &leads, &author, &values);
                    state[i] = DONE;
                    continue;
                }
                if state[i] != NEW {
                    continue;
                }
                state[i] = OPEN;
                stack.push((cell, true));
                let at = self.def(cell);
                let def = self.def_of(x, at, &x.sources[at.index()]);
                for s in def.needs() {
                    let below = self.cell_of(s);
                    if state[below.index()] == NEW {
                        stack.push((below, false));
                    }
                }
            }
        }
    }

    /// Turn the operator defining a cell at slot `at` round if it should
    /// be, and say whether the source leads to state; every cell below it
    /// is decided.
    fn orient_source(
        &self,
        x: &mut Expanded<'_>,
        at: SlotId,
        leads: &[Leads],
        author: &[bool],
        values: &[bool],
    ) -> Leads {
        let leads_from = |s: SlotId| leads[self.cell_of(s).index()].written;
        let changes = |s: SlotId| leads[self.cell_of(s).index()].changes;
        if let BuiltSource::Op(op, start, 2) = &x.sources[at.index()]
            && let PlannedOp::Spec(spec) = **op
            && let start = *start
            && author[at.index()]
            && let Some(turned) = spec.swapped()
            && !leads_from(x.op_inputs[start.index()])
            && leads_from(x.op_inputs[start.index() + 1])
        {
            x.op_inputs.swap(start.index(), start.index() + 1);
            if let BuiltSource::Op(op, ..) = &mut x.sources[at.index()] {
                **op = PlannedOp::Spec(turned);
            }
        }
        // A sum, a difference, a product or a quotient both of whose inputs
        // lead to state doesn't run backward (INTERACTION-2.2, ADR 0026
        // amended): its inverse
        // drops, as the compile's orientation has it.
        if let BuiltSource::Op(op, start, 2) = &x.sources[at.index()]
            && let PlannedOp::Spec(spec) = **op
            && let start = *start
            && author[at.index()]
            && let (a, b) = (x.op_inputs[start.index()], x.op_inputs[start.index() + 1])
            && changes(a)
            && changes(b)
            && (leads_from(a) || leads_from(b))
        {
            let both = match spec {
                OpSpec::Add => Some((OpSpec::AddBoth, false)),
                OpSpec::SameTruth => Some((OpSpec::Eq, false)),
                OpSpec::And => Some((OpSpec::AndBoth, false)),
                OpSpec::Or => Some((OpSpec::OrBoth, false)),
                OpSpec::Sub => Some((OpSpec::SubBoth, false)),
                OpSpec::RSub => Some((OpSpec::SubBoth, true)),
                OpSpec::Mul => Some((OpSpec::MulBoth, false)),
                OpSpec::Div => Some((OpSpec::DivBoth, false)),
                OpSpec::RDiv => Some((OpSpec::DivBoth, true)),
                _ => None,
            };
            if let Some((both, swap)) = both {
                if swap {
                    x.op_inputs.swap(start.index(), start.index() + 1);
                }
                if let BuiltSource::Op(op, ..) = &mut x.sources[at.index()] {
                    **op = PlannedOp::Spec(both);
                }
            }
        }
        let def = self.def_of(x, at, &x.sources[at.index()]);
        let written = match def.source {
            BuiltSource::Given(_) => !def.held_always(),
            _ => def.request_targets().any(leads_from),
        };
        // Computed, it changes with every value it reads, whatever its
        // inverse writes; but what picks among fixed values isn't one:
        // `$l[$k]` with the entries fixed is a constant, whatever `$k` is.
        let reads_one = |of: &dyn Fn(SlotId) -> bool| {
            !def.held_always() && def.source.reads(&x.op_inputs).any(of)
        };
        let is_fixed = |s: SlotId| leads[self.cell_of(s).index()].fixed;
        let fixed = match def.source {
            BuiltSource::Alias(s) => is_fixed(*s),
            BuiltSource::Op(op, ..) if matches!(**op, PlannedOp::Spec(OpSpec::Vec(v)) if v.picks()) => {
                def.request_targets().all(is_fixed)
            }
            _ => def.held_always() && values[at.index()],
        };
        let value = match def.source {
            BuiltSource::Given(_) => written && values[at.index()],
            _ => !fixed && reads_one(&|s| leads[self.cell_of(s).index()].value),
        };
        let changes = written
            || value
            || match def.source {
                BuiltSource::Op(..) if author[at.index()] => reads_one(&changes),
                _ => def.request_targets().any(changes),
            };
        Leads {
            written,
            changes,
            value,
            fixed,
        }
    }
}
