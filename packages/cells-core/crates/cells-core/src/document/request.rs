//! The request entry points: one tick, from a renderer's requests to the
//! cells that changed. A renderer may request only an input's cell; a submit
//! and a trigger are actions (`document/act.rs`), each carried out as one
//! tick of its own. A
//! tick runs the sticky pre-pass, inversion and recompute, then a rebuild if
//! a structural cell changed.

// The boundary of ADR 0114: what comes from outside the core is checked
// here, so nothing in it may panic on input.
#![warn(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]

use std::sync::Arc;

use super::{CellIdx, CompIdx, Document};
use crate::program::{Op, SymRun, VecOp};
use crate::tick::eval::{DirtyClosure, Recompute};
use crate::tick::invert::{PointRequest, invert_requests};
use crate::tick::{Request, TickOutcome};

/// Requests: one tick, from a renderer's requests to the cells that changed,
/// and the evaluator a tick uses.
impl Document {
    /// Apply requests: invert each to an essential cell (later requests win
    /// when two land on one cell), recompute, and report what changed. A
    /// request on a cell that is not interactive is refused, in `dropped`.
    pub fn request(&mut self, requests: &[Request]) -> TickOutcome {
        self.request_with_groups(requests, &[])
    }

    /// Holds every `<sort>`'s order where it is (`on`), as a reader's drag
    /// opens, or lets it follow its operands again, as the drag ends
    /// (#4314, ADR 0120's drag identity): one drag of a sorted point past
    /// its neighbor keeps moving the point it started on. One tick, no
    /// reader's: what it changes is reported as a request's is.
    pub fn pin_sorts(&mut self, on: bool) -> TickOutcome {
        let want = if on { 1.0 } else { 0.0 };
        let mut requests = Vec::new();
        for c in 0..self.n_components() {
            let comp = CompIdx::new(c as u32);
            let ty = self.component_type(comp);
            // An element that holds its order through a drag has a pin,
            // which a shuffle's, a constant, never moves.
            let Some(pi) = ty.prop_index("dragPin") else {
                continue;
            };
            let cells = self.comp_cells(comp);
            let Some(&pin) = cells.get(pi) else {
                continue;
            };
            if self.is_const(pin) || self.cells.get(pin.index()) == Some(&want) {
                continue;
            }
            if on {
                // Held at the order shown now. The element's own shape: a
                // sort of points has entries of its own (ADR 0053).
                let shape = self.components.shape(comp);
                let names = shape.sequences();
                let slots = |name: &str| {
                    let i = names.iter().position(|s| *s == name);
                    (i.map_or(0..0, |i| shape.sequence_slots(cells.len(), i)))
                        .filter_map(|pi| cells.get(pi).copied())
                        .collect::<Vec<_>>()
                };
                for (held, shown) in slots("pinnedOrder")
                    .into_iter()
                    .zip(slots("componentOrder"))
                {
                    if let Some(&value) = self.cells.get(shown.index()) {
                        requests.push(Request { cell: held, value });
                    }
                }
            }
            requests.push(Request {
                cell: pin,
                value: want,
            });
        }
        if requests.is_empty() {
            return TickOutcome::default();
        }
        self.tick(&requests, &[], false)
    }

    /// Requests a reader made of component `comp`, an input: refused, all
    /// in `dropped`, while `comp` is disabled (INHERITANCE-1.4, ADR 0122)
    /// and they ask for more than a move of it in a graph,
    /// else applied as [`Self::request`] applies them. Two inputs may show
    /// one cell (`$n` bound to both), so the cell alone does not say whose
    /// entry it is. A read-only document, drawn disabled throughout, still
    /// takes a reader's navigation (CORE-REQUESTS row 78).
    pub fn request_from(&mut self, comp: CompIdx, requests: &[Request]) -> TickOutcome {
        if comp.index() < self.n_components()
            && self.comp_disabled(comp)
            && !(self.read_only && self.is_navigation(requests))
            && (self.read_only || !self.only_moves(comp, requests))
        {
            return TickOutcome {
                dropped: requests.to_vec(),
                ..TickOutcome::default()
            };
        }
        self.entered_in = self.sliders_bound_beside(comp);
        let out = self.request(requests);
        self.entered_in.clear();
        out
    }

    /// The sliders, by key, bound to something other than input `comp`, each
    /// with the value it is bound to now: what `comp` writes to it is snapped
    /// to the value the slider shows (INTERACTION-2.3), where what is typed
    /// in the input a slider is bound to stays as typed (slider.bound).
    pub(super) fn sliders_bound_beside(&self, comp: CompIdx) -> Vec<(super::act::Key, f64)> {
        if self.loaded.bound_sliders.is_empty() {
            return Vec::new();
        }
        let typed_in = self.components.dast_node.get(comp.index());
        (self.bound_sliders().into_iter())
            .filter(|&(_, to, _, _)| typed_in != Some(&to))
            .filter_map(|(s, _, at, _)| Some((self.key(s), *self.cells.get(at.index())?)))
            .collect()
    }

    /// Each slider of numbers bound to a component: what it is bound to, the
    /// cell of that value, and the value the slider shows.
    fn bound_sliders(&self) -> Vec<(CompIdx, crate::dast::NodeId, CellIdx, f64)> {
        CompIdx::below(self.n_components())
            .filter_map(|s| {
                let node = self.components.dast_node.get(s.index())?;
                let (_, to) = *(self.loaded.bound_sliders.iter()).find(|(n, _)| n == node)?;
                let one = |prop| self.prop_cells(s, prop)?.first().copied();
                let shown = *self.cells.get(one("value")?.index())?;
                Some((s, to, one("preliminaryValue")?, shown))
            })
            .collect()
    }

    /// The writes that snap what an input wrote to a value sliders are bound
    /// to ([`Self::sliders_bound_beside`]), now that it is written.
    fn snapped_by_sliders(&mut self) -> Vec<Request> {
        let beside = std::mem::take(&mut self.entered_in);
        if beside.is_empty() {
            return Vec::new();
        }
        (self.bound_sliders().into_iter())
            .filter_map(|(s, _, cell, value)| {
                let key = self.key(s);
                let &(_, was) = beside.iter().find(|(k, _)| *k == key)?;
                let at = *self.cells.get(cell.index())?;
                (at.is_finite() && at != was && at != value && value.is_finite())
                    .then_some(Request { cell, value })
            })
            .collect()
    }

    /// Apply a point group: points dragged together, which keep their shape
    /// when one of them is constrained.
    pub fn request_points(&mut self, points: &[PointRequest]) -> TickOutcome {
        self.request_with_groups(&[], &[points.to_vec()])
    }

    /// Scalar requests and point groups in one tick, recomputed as
    /// `set_evaluator` chose.
    pub fn request_with_groups(
        &mut self,
        requests: &[Request],
        groups: &[Vec<PointRequest>],
    ) -> TickOutcome {
        // A student's change of an input is the input acting (ADR 0094):
        // what waits on it (`triggerWith`) is pressed after the tick.
        let acted = self.inputs_changed(requests);
        let stuck = |g: &Vec<PointRequest>| matches!(g[..], [p] if self.is_symbol_center(&p));
        if !groups.iter().any(stuck) {
            return self.tick_and_follow(requests, groups, true, &acted);
        }
        let (stay, groups): (Vec<_>, Vec<_>) = groups.iter().cloned().partition(stuck);
        let mut out = self.tick_and_follow(requests, &groups, true, &acted);
        out.dropped.extend(stay.iter().flatten().map(|p| Request {
            cell: p.cells[0],
            value: p.values[0],
        }));
        out
    }

    /// Whether `p` asks for the center of a circle that is a symbol, no
    /// number: the whole circle, which then stays where it was
    /// (INTERACTION-1.4, #4062), as a point alone does (#4775).
    fn is_symbol_center(&self, p: &PointRequest) -> bool {
        let symbol = |c: CellIdx| {
            (self.cells.get(c.index()))
                .is_some_and(|&x| crate::program::symbolic_handle(x).is_some())
        };
        p.cells.iter().any(|&c| symbol(c))
            && (self.components.component_type.iter().enumerate()).any(|(c, ty)| {
                let c = CompIdx::from_index(c);
                ty.def().flags.center_in_numbers
                    && ["cx", "cy"].iter().zip(p.cells).all(|(name, cell)| {
                        self.prop_cells(c, name)
                            .is_some_and(|cells| cells.first() == Some(&cell))
                    })
            })
    }

    /// A tick on any cell, without the check that it is an input's.
    #[cfg_attr(not(feature = "testing"), allow(dead_code))]
    pub(crate) fn tick_unchecked(&mut self, requests: &[Request]) -> TickOutcome {
        self.tick_and_follow(requests, &[], false, &[])
    }

    /// Choose how ticks recompute: "full" or "dirty-closure" (the
    /// default). False for any other name.
    pub fn set_evaluator(&mut self, name: &str) -> bool {
        match Recompute::named(name) {
            Some(r) => {
                self.recompute = r;
                true
            }
            None => false,
        }
    }

    /// Make the document read only, as the host's `readOnly` flag does:
    /// every request and action is then refused, all of it in `dropped`,
    /// and nothing changes, as the current core refuses every update.
    pub fn set_read_only(&mut self, read_only: bool) {
        self.read_only = read_only;
    }

    /// Submit answers as their responses change, as the host's
    /// `autoSubmit` flag does: after a tick that changes an answer's
    /// response to other than what it last submitted, the answer is
    /// submitted, in the same tick. The current core waits a second for
    /// more changes and then submits once; here each such tick submits, so
    /// a point dragged over several ticks counts several submissions, and
    /// under a `maxNumAttempts` can use them up before it stops.
    pub fn set_auto_submit(&mut self, auto_submit: bool) {
        self.auto_submit = auto_submit;
    }

    /// Whether answers submit themselves (`set_auto_submit`).
    pub fn auto_submit(&self) -> bool {
        self.auto_submit
    }

    /// Whether the document is read only (`set_read_only`).
    pub fn read_only(&self) -> bool {
        self.read_only
    }

    /// The name of how ticks recompute.
    pub fn evaluator(&self) -> &'static str {
        self.recompute.name()
    }

    /// One tick, no follow-ups.
    pub(super) fn tick(
        &mut self,
        requests: &[Request],
        groups: &[Vec<PointRequest>],
        checked: bool,
    ) -> TickOutcome {
        let (mut out, regrids) = self.tick_once(requests, groups, checked);
        // A matrix input asked for a matrix of another size took the size:
        // with its boxes made, it takes the matrix (#5249).
        if out.rebuilt && !regrids.is_empty() {
            let again: Vec<Request> = (regrids.iter())
                .filter(|&&(comp, ty, ..)| {
                    comp.index() < self.n_components() && self.component_type(comp) == ty
                })
                .filter_map(|&(comp, _, prop, value)| {
                    let cell = *self.comp_cells(comp).get(prop)?;
                    Some(Request { cell, value })
                })
                .collect();
            let (more, _) = self.tick_once(&again, &[], false);
            out.rebuild_passes += more.rebuild_passes;
            out.dropped.extend(more.dropped);
            out.refusals.extend(more.refusals);
        }
        // A submission's credit is recorded once its tick has settled what
        // the submitted responses earn (#3009): a tick of its own.
        let mut stores = self.credit_stores(&out.changed, out.rebuilt);
        // What is entered now is known once it has settled, too.
        stores.extend(self.entered_clears());
        stores.extend(self.moved_from_written());
        stores.extend(self.snapped_by_sliders());
        if !stores.is_empty() {
            let (more, _) = self.tick_once(&stores, &[], false);
            if more.rebuilt {
                out.rebuilt = true;
                out.changed.clear();
            } else if !out.rebuilt {
                for c in more.changed {
                    if !out.changed.contains(&c) {
                        out.changed.push(c);
                    }
                }
            }
            out.dropped.extend(more.dropped);
        }
        out
    }

    /// The writes that forget each value written into a sequence whose
    /// `from` or `step` is no longer the one it was written at, so that it
    /// doesn't come back when they change back (sequence.written-entry,
    /// #5239).
    fn moved_from_written(&self) -> Vec<Request> {
        let program = &self.built.program;
        let Some(k) = (program.vecs.iter()).position(|v| *v == VecOp::SequenceWritten) else {
            return Vec::new();
        };
        let now = |c: CellIdx| cell_value(&self.built.cells, c);
        (program.instrs.iter())
            .filter_map(|ins| match ins.op {
                Op::Vec(n, _, v, start) if v.index() == k => {
                    Some(program.operands_at(start, n as usize))
                }
                _ => None,
            })
            .filter_map(|inputs| {
                let &[own, written, was_from, was_step, from, step] = inputs else {
                    return None;
                };
                // A select's is over the value it drew, its key.
                let same = |a, b| now(a).to_bits() == now(b).to_bits();
                let moved = !same(was_from, from) || !same(was_step, step);
                (own != from && moved && !now(written).is_nan()).then_some(Request {
                    cell: written,
                    value: crate::compile::ir::NO_VALUE,
                })
            })
            .collect()
    }

    /// One tick: the requests inverted and applied, and what they change
    /// recomputed.
    /// With the matrix inputs whose grid it resized for a matrix of
    /// another size, as (component, its type, its grid's prop, the matrix):
    /// asked again after the rebuild (#5249).
    fn tick_once(
        &mut self,
        requests: &[Request],
        groups: &[Vec<PointRequest>],
        checked: bool,
    ) -> (TickOutcome, Vec<Regrid>) {
        let mut tick = TickOutcome::default();
        // What reads more of a collection than it takes before the writes.
        let past = self.past_cap();
        // A request on a cell that is not an input's is refused (ADR 0018),
        // as is a reader's on a disabled input's (ADR 0122),
        // and one whose inverse would write a value reaching its cell along
        // more than one path, where it cannot land (ADR 0026).
        // An infinite ask is never meaningful state (NaN is: an emptied
        // input), and the current core rejects it; drop it before inverting,
        // with any value the cell cannot hold (a number asked of a math cell).
        let (mut accepted, refused): (Vec<Request>, Vec<Request>) =
            requests.iter().partition(|r| {
                // A read-only document, drawn disabled throughout, still
                // takes a reader's navigation (CORE-REQUESTS row 78).
                (!checked
                    || (self.is_interactive(r.cell)
                        && (!self.is_disabled(r.cell)
                            || (self.read_only && self.is_navigation_cell(r.cell)))))
                    && !self.is_refused(r.cell)
                    && (!r.value.is_infinite() || self.accepts_infinity(r.cell))
                    && self.can_hold(r.cell, r.value)
            });
        tick.dropped.extend(refused);
        let mut finite_groups: Vec<Vec<PointRequest>> = Vec::with_capacity(groups.len());
        for g in groups {
            // As a lone request is: an infinite ask, a cell no input's, or
            // a value the cell cannot hold (a number asked of a math cell,
            // which a later read would take for an expression's handle).
            let refused = |p: &PointRequest| {
                p.values.iter().any(|v| v.is_infinite())
                    || (checked
                        && !p
                            .cells
                            .iter()
                            .all(|&c| self.is_interactive(c) && !self.is_disabled(c)))
                    || p.cells.iter().any(|&c| self.is_refused(c))
                    || p.cells
                        .iter()
                        .zip(p.values)
                        .any(|(&c, v)| !self.can_hold(c, v))
            };
            if g.iter().any(refused) {
                tick.dropped.extend(g.iter().map(|p| Request {
                    cell: p.cells[0],
                    value: p.values[0],
                }));
            } else {
                finite_groups.push(g.clone());
            }
        }
        self.snap_sticky(&mut accepted, &mut finite_groups);
        let essentials = self.essentials();
        let mut inv = self.inverted(&accepted, &finite_groups);
        // A number takes no math, so a request one of whose writes is a
        // math that is no number is refused whole, never half applied
        // (INTERACTION-1.1, ACTIONS-1.4). Which one it is, each inverted
        // alone tells.
        // Nor does a `<number>` or an `<integer>` take what a reader emptied,
        // by a request or in an edit an input enters, whose base it resets.
        let entry = checked || requests.iter().any(|r| r.value == super::NO_EDIT);
        let refuses = |doc: &Self, inv: &crate::tick::invert::Inversion| {
            doc.writes_math_to_number(inv) || entry && doc.empties_a_number(inv)
        };
        if refuses(self, &inv) {
            accepted.retain(|&r| {
                let alone = self.inverted(&[r], &[]);
                let refused = refuses(self, &alone);
                if refused {
                    tick.dropped.push(r);
                }
                !refused
            });
            inv = self.inverted(&accepted, &finite_groups);
        }
        // A matrix input without size controls takes no matrix of another
        // size (matrixInput.bound-fixed-size, #5249): a request that would
        // resize one is refused whole.
        let resizes_fixed = |doc: &Self, inv: &crate::tick::invert::Inversion| {
            (inv.regrids.iter()).any(|&(cell, value)| {
                doc.regrid(cell, value)
                    .is_some_and(|(comp, ..)| !doc.shows_size_controls(comp))
            })
        };
        if resizes_fixed(self, &inv) {
            accepted.retain(|&r| {
                let alone = self.inverted(&[r], &[]);
                let refused = resizes_fixed(self, &alone);
                if refused {
                    tick.dropped.push(r);
                }
                !refused
            });
            inv = self.inverted(&accepted, &finite_groups);
        }
        tick.dropped.extend(inv.dropped);
        let regrids: Vec<Regrid> = (inv.regrids.iter())
            .filter_map(|&(cell, value)| self.regrid(cell, value))
            .collect();
        let exact = inv.exact;
        // The cells of maths, a point's own coordinates among them, which
        // are maths too: `1/2` entered in one stays 1/2.
        let mut maths = if exact.is_empty() {
            Default::default()
        } else {
            self.math_value_cells()
        };
        maths.extend((exact.iter().map(|&(cell, _)| cell)).filter(|&cell| {
            self.owned_by(cell, |ty| ty.is_graphical() && ty.prop_index("x").is_some())
        }));
        // Those whose state is a math's own: its number, or a tuple's; a
        // math cell holds a handle, which is no number to look one up by.
        let owned: crate::fx::HashSet<CellIdx> = exact
            .iter()
            .map(|&(cell, _)| cell)
            .filter(|&cell| {
                self.built.value_types.get(cell.index()) == Some(&crate::program::ValueType::Number)
                    && self.owned_by(cell, |ty| {
                        ty.prop_index("expr").is_some() && ty.prop_index("written").is_some()
                    })
            })
            .collect();
        let mut writes = inv.writes;
        // An answer whose credit depends on what the tick changes was not
        // just submitted (ADR 0097).
        self.clear_just_submitted(&mut writes);
        self.keep_anchors(&mut writes);
        self.settle_typed(&mut writes, &essentials);
        let mut sym = SymRun {
            state: &mut self.built.sym,
            engine: &mut self.math.engine,
            texts: Some(crate::program::Texts {
                strings: &mut self.built.strings,
                interned: &mut self.built.interned,
                added: &mut self.session.runtime_strings,
                typed: &self.session.typed,
            }),
        };
        // The values the tick overwrites, so a failed rebuild can undo it.
        let mut before: Vec<(CellIdx, f64)> = Vec::new();
        // Every essential cell a request writes is touched (ADR 0017), even
        // with the value it had: a student who puts a point back where it
        // started put it there.
        let mut newly_touched = Vec::new();
        for &(cell, _) in &writes {
            let slot = (cell.index().checked_sub(essentials.start))
                .filter(|_| essentials.contains(&cell.index()))
                .and_then(|k| self.built.structure.essential_slots.get(k));
            if let Some(&at) = slot
                && Arc::make_mut(&mut self.session.touched).insert(at)
            {
                newly_touched.push(at);
            }
        }
        // A write clears the exact number its cell had; one a reader typed
        // into a `<math>` lowered to numbers sets it (ADR 0141).
        // A cell whose exact number changes changed, though its number may
        // not have (5/2 to 2.5): what shows it is shown again.
        let mut exact_changed: Vec<CellIdx> = Vec::new();
        if !sym.state.exact.is_empty() || !exact.is_empty() {
            // A math's own number keeps it as typed; one it reads elsewhere
            // (a `<number>`'s), the exact number.
            let new: crate::fx::FxMap<CellIdx, crate::program::Exact> = exact
                .into_iter()
                .filter_map(|(cell, h)| {
                    let own = owned.contains(&cell);
                    let h = crate::program::Exact::of_typed(sym.engine, crate::sym::Handle::new(h));
                    let exact = || sym.engine.is_exact_number(h.number());
                    if own {
                        Some((cell, h))
                    } else {
                        (maths.contains(&cell) && exact())
                            .then(|| (cell, crate::program::Exact::new(h.number())))
                    }
                })
                .collect();
            for &(cell, _) in &writes {
                let old = sym.state.exact.remove(&cell);
                let now = new.get(&cell).copied();
                if let Some(h) = now {
                    sym.state.exact.insert(cell, h);
                }
                if old != now {
                    exact_changed.push(cell);
                }
            }
        }
        for (cell, mut value) in writes {
            // What a reader empties (the plain NaN) is the blank, in a
            // number or a text whatever it held (a circle's radius, a
            // vertex's coordinate), as in the current core; what an action
            // computes with no value (`0/0`) is `NaN`, which a saved state
            // tells from the blank.
            let types = &self.built.value_types;
            if value.is_nan()
                && crate::program::symbolic_handle(value).is_none()
                && matches!(
                    types.get(cell.index()),
                    Some(crate::program::ValueType::Number | crate::program::ValueType::Text)
                )
                && checked
            {
                value = crate::program::MISSING;
            }
            let old = cell_value(&self.built.cells, cell);
            // Two symbolic numbers differ by their maths (ADR 0139, 6).
            if crate::program::differs(value, old) {
                write_cell(&mut self.built.cells, cell, value);
                before.push((cell, old));
                tick.changed.push(cell);
            }
        }
        for cell in exact_changed {
            if !tick.changed.contains(&cell) {
                tick.changed.push(cell);
            }
        }
        if !tick.changed.is_empty() {
            match self.recompute {
                Recompute::Full => self.built.program.run_all_tracking(
                    &mut sym,
                    &mut self.built.cells,
                    &mut tick.changed,
                ),
                Recompute::DirtyClosure => self
                    .built
                    .dirty
                    .get_or_insert_with(|| {
                        DirtyClosure::new(&self.built.program, self.built.cells.len())
                    })
                    .recompute(
                        &self.built.program,
                        &mut sym,
                        &mut self.built.cells,
                        &mut tick.changed,
                    ),
            }
            // A count no repeat follows (a text's items, #2988) takes no
            // rebuild of its own, but may go past what reads it takes.
            let texts_changed = (tick.changed.iter()).any(|c| {
                self.built.value_types.get(c.index()) == Some(&crate::program::ValueType::Text)
            });
            let grown = |doc: &Self| (doc.built.past_cap()).any(|(node, ..)| !past.contains(&node));
            if !self.structure_settled() || grown(self) {
                self.note_submitted(&tick.changed);
                match self.rebuild_for_request(past) {
                    Ok(passes) => {
                        tick.rebuilt = true;
                        tick.rebuild_passes = passes;
                        tick.changed.clear();
                    }
                    Err(e) => {
                        // The document could not take the structure the
                        // writes ask for. Undo them, so an input never
                        // shows a count its iterations do not match, and
                        // report every request of the tick as dropped.
                        for &(cell, old) in &before {
                            write_cell(&mut self.built.cells, cell, old);
                            // A typed text put back is its input's again.
                            if let Some(owner) = self.session.typed.owner(old) {
                                Arc::make_mut(&mut self.session.typed).reinstate(old, owner);
                            }
                        }
                        let touched = Arc::make_mut(&mut self.session.touched);
                        for at in &newly_touched {
                            touched.remove(at);
                        }
                        self.recompute();
                        tick.changed.clear();
                        tick.dropped.extend(accepted);
                        tick.dropped
                            .extend(finite_groups.iter().flatten().map(|p| Request {
                                cell: p.cells[0],
                                value: p.values[0],
                            }));
                        let refused = std::mem::take(&mut tick.dropped);
                        self.refuse(&mut tick, &e, &refused);
                        tick.dropped = refused;
                    }
                }
            }
            // A list now shorter, or a text of fewer items: what was an
            // error for its length may read it.
            let may_recompile = tick.rebuilt || texts_changed;
            if may_recompile && !tick.rebuilt {
                self.note_submitted(&tick.changed);
            }
            if may_recompile && let Some(passes) = self.recompile_for_shorter() {
                tick.rebuilt = true;
                tick.rebuild_passes += passes;
                tick.changed.clear();
            }
        }
        (tick, regrids)
    }
}

/// A matrix input to ask for a matrix again after the rebuild its size
/// made: (component, its type, its grid's prop, the matrix; #5249).
type Regrid = (CompIdx, crate::components::ComponentType, usize, f64);

impl Document {
    /// The matrix input whose grid is `cell`, asked for `value`, a matrix
    /// of another size (#5249).
    fn regrid(&self, cell: CellIdx, value: f64) -> Option<Regrid> {
        (0..self.n_components() as u32)
            .map(CompIdx::new)
            .find_map(|comp| {
                let ty = self.component_type(comp);
                let prop = ty.prop_index("expr")?;
                (self.comp_cells(comp).get(prop) == Some(&cell)).then_some((comp, ty, prop, value))
            })
    }

    /// Whether matrix input `comp` shows its size controls: unless
    /// `showSizeControls` is written false.
    fn shows_size_controls(&self, comp: CompIdx) -> bool {
        (self.attr_through(comp, "showSizeControls"))
            .is_none_or(|text| !text.trim().eq_ignore_ascii_case("false"))
    }

    /// Settle what `writes` carries that was typed (`program::Typed`): a
    /// pending text written to an essential cell becomes that cell's text,
    /// replacing the one before; a typed text written to any essential
    /// cell but its owner's is written as interned text, since the owner's
    /// next keystroke drops it, and its owner takes the interned text too,
    /// so the two compare equal as ids (an answer's submitted response and
    /// its live one, say).
    pub(super) fn settle_typed(
        &mut self,
        writes: &mut Vec<(CellIdx, f64)>,
        essentials: &std::ops::Range<usize>,
    ) {
        use crate::program::Typed;
        if !writes.iter().any(|&(_, v)| Typed::is_typed(v)) {
            return;
        }
        let slot_of = |doc: &Self, cell: CellIdx| {
            (cell.index().checked_sub(essentials.start))
                .filter(|_| essentials.contains(&cell.index()))
                .and_then(|k| doc.built.structure.essential_slots.get(k))
                .copied()
        };
        let mut owners_too = Vec::new();
        for (cell, value) in writes.iter_mut() {
            let (cell, v) = (*cell, *value);
            if !Typed::is_typed(v) {
                continue;
            }
            let at = slot_of(self, cell);
            let owner = self.session.typed.owner(v);
            match (owner, at) {
                (Some(o), Some(at)) if o == at => {}
                (None, Some(at)) if self.session.typed.is_pending(v) => {
                    Arc::make_mut(&mut self.session.typed).adopt(v, at);
                }
                _ => {
                    let copy = self.built.interned_copy(
                        v,
                        &mut self.session.runtime_strings,
                        &self.session.typed,
                    );
                    *value = copy;
                    let owner_cell = owner.and_then(|o| {
                        let k = self
                            .built
                            .structure
                            .essential_slots
                            .iter()
                            .position(|&s| s == o)?;
                        Some(CellIdx::new((essentials.start + k) as u32))
                    });
                    if let Some(c) = owner_cell
                        && self
                            .built
                            .cells
                            .get(c.index())
                            .is_some_and(|o| o.to_bits() == v.to_bits())
                    {
                        owners_too.push((c, copy));
                    }
                }
            }
        }
        for (c, copy) in owners_too {
            if !writes.iter().any(|&(w, _)| w == c) {
                writes.push((c, copy));
            }
        }
    }
}

/// Actions and presentation: a trigger carried out as a tick of its own; an
/// element's literal attributes, which the core does not keep as state.
impl Document {
    /// Press a button, an action: its type's action `trigger` (a
    /// `<triggerSet>` presses each child, an `<updateValue>` requests its
    /// `newValue`'s current value on its target), as one tick. A target is
    /// not interactive: only the press writes it.
    pub fn trigger(&mut self, comp: crate::document::CompIdx) -> TickOutcome {
        self.act(comp, "trigger", &[])
    }

    /// The tag the element a component was made from was written with: a
    /// `<feedback>`'s, which is a `<conditionalContent>`, say. None for a
    /// component made from no element (a copy).
    pub fn written_tag(&self, comp: crate::document::CompIdx) -> Option<&str> {
        self.tag_at(*self.components.dast_node.get(comp.index())?)
    }

    /// The tag `node` was written with, the empty text for no element.
    fn tag_at(&self, node: crate::dast::NodeId) -> Option<&str> {
        if node == crate::dast::NodeId::NONE {
            return None;
        }
        let id = *self.loaded.written.get(node.index())?;
        Some(self.strings.get(id))
    }

    /// Whether `comp` is a `<feedback>`, drawn as a box of its own, or a copy
    /// of one by a reference, to it or to what holds it.
    pub(crate) fn is_feedback(&self, comp: crate::document::CompIdx) -> bool {
        self.source_tag(comp) == Some("feedback")
    }

    /// The tag `comp` was written with, or for a copy its source: a graph's
    /// `<yLabel>` in a copy of the graph (#6003), a `<feedback>` a reference
    /// names.
    pub(crate) fn source_tag(&self, comp: crate::document::CompIdx) -> Option<&str> {
        let mut at = Some(comp);
        while let Some(c) = at {
            let made_from = || self.tag_at(*self.components.ref_node.get(&c)?);
            let written = |tag: &&str| !tag.is_empty();
            if let Some(tag) =
                (self.written_tag(c).filter(written)).or_else(|| made_from().filter(written))
            {
                return Some(tag);
            }
            at = self.components.referent(c);
        }
        None
    }

    /// The text of a literal attribute of the element a component was made
    /// from: presentation the core does not keep as state (a style number,
    /// decimals to display, a width). None for a copy, which has no
    /// element (but for one of an extend, whose it is), and for an attribute
    /// holding a reference.
    pub fn attr_text(&self, comp: crate::document::CompIdx, name: &str) -> Option<String> {
        let mut node = *self.components.dast_node.get(comp.index())?;
        if node == crate::dast::NodeId::NONE {
            node = *self.components.ref_node.get(&comp)?;
        }
        let attrs = &self.loaded.literal_attrs;
        // A renamed attribute's new spelling first, then its old.
        let written = attrs.of(node);
        let find = |want: &str| {
            written
                .iter()
                .find(|&&(n, _)| self.strings.get(n).eq_ignore_ascii_case(want))
        };
        let &(_, value) = match crate::dast::renamed(name) {
            Some(&(new, old)) => find(new).or_else(|| find(old)),
            None => find(name),
        }?;
        Some(attrs.text(&self.strings, value).to_string())
    }

    /// Whether `comp` writes a reference as its `ref` (`ref="$P"`), whether
    /// or not it names anything. Text (`ref="hello"`) is none.
    pub(crate) fn writes_ref(&self, comp: crate::document::CompIdx) -> bool {
        let Some(&node) = self.components.dast_node.get(comp.index()) else {
            return false;
        };
        node != crate::dast::NodeId::NONE && self.loaded.literal_attrs.references_ref(node)
    }

    /// Whether math input `comp` writes a `prefillLatex` it does not start
    /// as ([`crate::dast::LiteralAttrs::overrules_latex`]).
    pub(crate) fn overrules_latex(&self, comp: crate::document::CompIdx) -> bool {
        (self.components.dast_node.get(comp.index()))
            .is_some_and(|&node| self.loaded.literal_attrs.overrules_latex(node))
    }

    /// The `lang` component `comp` writes, in lower case, where it is a
    /// document in another (#5574).
    pub(crate) fn nested_lang(&self, comp: crate::document::CompIdx) -> Option<String> {
        if !self
            .component_type(comp)
            .plays(crate::components::Role::Root)
        {
            return None;
        }
        self.parent(comp)?;
        let lang = self.attr_through(comp, "lang")?.trim().to_lowercase();
        (!lang.is_empty()).then_some(lang)
    }

    /// The language `comp`, a document in another, is marked as being in:
    /// its own, where that isn't the one around it
    /// (document.marked-language).
    pub(crate) fn marked_lang(&self, comp: CompIdx) -> Option<String> {
        self.nested_lang(comp)?;
        let own = self.language_at(comp);
        let around = self.language_at(self.parent(comp)?);
        (!own.eq_ignore_ascii_case(&around)).then_some(own)
    }

    /// The language of the document component `comp` is, or is in: the
    /// host's tag for it, else as written, else English.
    fn language_at(&self, mut comp: CompIdx) -> String {
        let words = self.math.engine.words();
        let tag = |place| Some(words.as_deref()?.at(place).get("locale")?.to_string());
        loop {
            if let Some(lang) = self.nested_lang(comp) {
                let place = words.as_deref().map_or(0, |w| w.place_of(&lang));
                return (place != 0).then(|| tag(place)).flatten().unwrap_or(lang);
            }
            let Some(up) = self.parent(comp) else { break };
            comp = up;
        }
        tag(0)
            .or_else(|| self.attr_through(comp, "lang"))
            .map(|lang| lang.trim().to_string())
            .filter(|lang| !lang.is_empty())
            .unwrap_or_else(|| "en".to_string())
    }

    /// [`Self::attr_text`] of `comp`, else of the nearest of its referents
    /// that writes it: a reference is shown as its referent is, unless it
    /// says otherwise (ADR 0024), as the bridge's `attrThrough`. A setting
    /// written with a reference (`boxed="$b"`) is what its echo holds, as
    /// an author would write it; a view that reads one has its cells from
    /// [`Self::setting_reads`].
    pub fn attr_through(&self, comp: crate::document::CompIdx, name: &str) -> Option<String> {
        if let Some(name) = self
            .settings_written_to()
            .find(|given| crate::dast::same_attr(given, name))
            && let Some(text) = self.setting_text(comp, name)
        {
            return Some(text);
        }
        let written_to = self
            .settings_written_to()
            .any(|given| crate::dast::same_attr(given, name));
        let mut k = Some(comp);
        while let Some(at) = k {
            // A copy of one whose echo no port of its type's table holds
            // has none of its own: its referent's.
            if written_to
                && at != comp
                && let Some(text) = self.setting_text(at, name)
            {
                return Some(text);
            }
            if let Some(text) = self.attr_text(at, name) {
                return Some(text);
            }
            if let Some(name) = self
                .settings_given(at)
                .find(|given| crate::dast::same_attr(given, name))
            {
                return (self.setting_text(comp, name)).or_else(|| self.setting_text(at, name));
            }
            k = self.referent(at);
        }
        None
    }

    /// The component `comp` is again, through each `extend`: itself where
    /// it extends nothing, or is a copy.
    pub(crate) fn extended_source(
        &self,
        comp: crate::document::CompIdx,
    ) -> crate::document::CompIdx {
        let mut at = comp;
        for _ in 0..64 {
            let node = self.components.dast_node.get(at.index());
            let copied = node.is_some_and(|n| self.loaded.unlinked.binary_search(n).is_ok());
            let Some(next) = self.components.referent(at).filter(|_| !copied) else {
                break;
            };
            at = next;
        }
        at
    }

    /// [`Self::attr_through`] of what the element of `comp` writes itself,
    /// not of its referents.
    pub(crate) fn setting_written(
        &self,
        comp: crate::document::CompIdx,
        name: &str,
    ) -> Option<String> {
        self.attr_text(comp, name).or_else(|| {
            let name = (self.settings_given(comp)).find(|g| crate::dast::same_attr(g, name))?;
            self.setting_text(comp, name)
        })
    }

    /// The settings the element of `comp` writes with a reference, which
    /// its type echoes.
    fn settings_given(
        &self,
        comp: crate::document::CompIdx,
    ) -> impl Iterator<Item = &'static str> + '_ {
        let given = &self.loaded.given_settings;
        let node = (self.components.dast_node.get(comp.index()).copied())
            .filter(|&n| n != crate::dast::NodeId::NONE);
        let from = node.map_or(given.len(), |n| given.partition_point(|&(at, _)| at < n));
        given
            .iter()
            .skip(from)
            .take_while(move |&&(at, _)| Some(at) == node)
            .map(|&(_, name)| name)
    }

    /// The settings a write may change, on any element
    /// ([`given_settings`](crate::components::derived::given_settings)).
    fn settings_written_to(&self) -> impl Iterator<Item = &'static str> + '_ {
        (self.loaded.given_settings.iter().rev())
            .take_while(|(node, _)| *node == crate::dast::NodeId::NONE)
            .map(|&(_, name)| name)
    }

    /// The cell of the echo `name` of `comp` (ADR 0124): its type table's,
    /// or one planned in a port of no table; and whether it is a flag, and
    /// whether a text.
    fn setting_cell(
        &self,
        comp: crate::document::CompIdx,
        name: &str,
    ) -> Option<(CellIdx, bool, bool)> {
        let ty = self.component_type(comp);
        if let Some(pi) = (ty.prop_defs().iter()).position(|d| d.name == name && d.is_setting()) {
            let def = ty.prop_defs().get(pi)?;
            // Read as its row is planned: a slider's `width` is a text.
            let text = def.text
                || ty.prop_type(name).and_then(|of| of.value_kind())
                    == Some(crate::compile::api::ValueKind::Text);
            return Some((*self.comp_cells(comp).get(pi)?, def.boolean, text));
        }
        let echo = crate::components::derived::echoes_of(ty)
            .find(|(_, d)| d.name == name)
            .and_then(|(_, d)| d.echo)?;
        Some((self.echo_cell(comp, name)?, echo.boolean(), echo.text()))
    }

    /// What the echo `name` of `comp` holds, as an author would write it;
    /// none where the load keeps no value, or it holds none.
    fn setting_text(&self, comp: crate::document::CompIdx, name: &str) -> Option<String> {
        let (cell, flag, text) = self.setting_cell(comp, name)?;
        let v = *self.cells.get(cell.index()).filter(|_| self.keeps(cell))?;
        if v.is_nan() {
            return None;
        }
        Some(if flag {
            (v != 0.0).to_string()
        } else if text {
            self.text_of(v)?.to_string()
        } else {
            v.to_string()
        })
    }

    /// The cells [`Self::attr_through`] reads of `comp`: the echo of each
    /// setting it, or what it refers to, writes with a reference.
    pub(crate) fn setting_reads(&self, comp: crate::document::CompIdx) -> Vec<CellIdx> {
        let mut cells: Vec<CellIdx> = (self.settings_written_to())
            .filter_map(|name| Some(self.setting_cell(comp, name)?.0))
            .filter(|&cell| self.keeps(cell))
            .collect();
        let chosen = &self.components.chosen;
        let any = !self.loaded.given_settings.is_empty() || !chosen.is_empty();
        let mut k = any.then_some(comp);
        while let Some(at) = k {
            let index = chosen.get(&at).into_iter().flat_map(|c| &c.index);
            cells.extend(index.map(|&(cell, _)| cell));
            cells.extend(
                self.settings_given(at)
                    .chain(self.settings_written_to().filter(|_| at != comp))
                    .filter_map(|name| {
                        let held = self.setting_cell(comp, name);
                        Some(held.or_else(|| self.setting_cell(at, name))?.0)
                    })
                    .filter(|&cell| self.keeps(cell)),
            );
            k = self.referent(at);
        }
        cells
    }

    /// Every literal attribute of every element (`name` aside), keyed by
    /// DAST node.
    pub fn literal_attrs(&self) -> Vec<(crate::dast::NodeId, Vec<(&str, String)>)> {
        let literal = &self.loaded.literal_attrs;
        literal
            .iter()
            .filter_map(|(n, attrs)| {
                let attrs: Vec<(&str, String)> = attrs
                    .iter()
                    .map(|&(k, v)| (self.strings.get(k), v))
                    .filter(|(k, _)| !k.eq_ignore_ascii_case("name"))
                    .map(|(k, v)| (k, literal.text(&self.strings, v).to_string()))
                    .collect();
                (!attrs.is_empty()).then_some((n, attrs))
            })
            .collect()
    }
}

/// The tick's reads and writes of the cells the inverse chose, which are
/// this build's: the core's invariant, past the boundary's checks (ADR
/// 0114), so a broken one is a core bug.
#[allow(
    clippy::indexing_slicing,
    reason = "the inverse writes only this build's cells"
)]
fn cell_value(cells: &[f64], cell: CellIdx) -> f64 {
    cells[cell.index()]
}

/// See [`cell_value`].
#[allow(
    clippy::indexing_slicing,
    reason = "the inverse writes only this build's cells"
)]
fn write_cell(cells: &mut [f64], cell: CellIdx, value: f64) {
    cells[cell.index()] = value;
}

impl Document {
    /// What `requests` and `groups` write, inverted over the document as it
    /// is.
    fn inverted(
        &mut self,
        requests: &[Request],
        groups: &[Vec<PointRequest>],
    ) -> crate::tick::invert::Inversion {
        let essentials = self.essentials();
        // The build's symbolic state and the document's engine, which are
        // separate fields, so both are lent at once.
        let mut sym = SymRun {
            state: &mut self.built.sym,
            engine: &mut self.math.engine,
            texts: Some(crate::program::Texts {
                strings: &mut self.built.strings,
                interned: &mut self.built.interned,
                added: &mut self.session.runtime_strings,
                typed: &self.session.typed,
            }),
        };
        invert_requests(
            &self.built.program,
            &mut sym,
            &self.built.cells,
            essentials,
            requests,
            groups,
        )
    }

    /// Whether a write of `inv` gives a number a math that is no number:
    /// the own value of a type with a value and no expression (a
    /// `<number>`, an `<integer>`, a `<slider>`), or a number leaf that is
    /// no math's value (ADR 0139, amended). A `<number>` that shows a
    /// math's value or a coordinate shares its cell and doesn't own it. An
    /// entry a list of numbers holds takes none either.
    fn writes_math_to_number(&self, inv: &crate::tick::invert::Inversion) -> bool {
        let symbolic = |v: f64| crate::program::symbolic_handle(v).is_some();
        if !inv.writes.iter().any(|&(_, v)| symbolic(v)) {
            return false;
        }
        let maths = self.math_value_cells();
        let numbers = self.value_cells(Self::number_value);
        inv.writes.iter().any(|(cell, v)| {
            symbolic(*v)
                && (self.owned_by(*cell, |ty| {
                    numbers.contains(cell) && Self::number_value(ty).is_some()
                        // A math's own list is its tuple's entries.
                        || ty.prop_index("expr").is_none()
                            && ty.shape().entry() == Some(crate::components::EntryKind::Number)
                }) || inv.symbolic_leaves.contains(cell) && !maths.contains(cell))
        })
    }

    /// Whether a write of `inv` empties a number a value tag holds as its
    /// own (a `<number>`'s, an `<integer>`'s), a list of numbers as an entry
    /// (#5669) or a tag as a property (an image's `aspectRatio`, #3202): a
    /// bound input writes one a number or nothing (INTERACTION-1.1).
    fn empties_a_number(&self, inv: &crate::tick::invert::Inversion) -> bool {
        inv.writes.iter().any(|&(cell, v)| {
            v.is_nan()
                && crate::program::symbolic_handle(v).is_none()
                && self.built.value_types.get(cell.index())
                    == Some(&crate::program::ValueType::Number)
                && self.owned_by(cell, |ty| {
                    !ty.is_input()
                        && !ty.is_graphical()
                        && (Self::number_value(ty).is_some()
                            || ty.prop_index("expr").is_none()
                                && matches!(
                                    ty.shape().entry(),
                                    // None: a number a tag that is no value
                                    // holds (an image's `aspectRatio`).
                                    None | Some(crate::components::EntryKind::Number)
                                ))
                })
        })
    }

    /// The value prop of a type with a value and no expression.
    fn number_value(ty: crate::components::ComponentType) -> Option<usize> {
        (ty.prop_index("expr").is_none())
            .then(|| ty.prop_index("value"))
            .flatten()
    }

    /// Whether the element whose state essential cell `cell` is, not one
    /// that shares it, is of a type `of` holds of.
    fn owned_by(
        &self,
        cell: CellIdx,
        of: impl Fn(crate::components::ComponentType) -> bool,
    ) -> bool {
        (cell.index().checked_sub(self.essentials().start))
            .and_then(|k| self.built.structure.essential_keys.get(k))
            .is_some_and(|&(key, _)| of(self.loaded.keys.key_type(key)))
    }

    /// The cell of the prop `of` gives for a component's type, of every
    /// component it gives one.
    fn value_cells(
        &self,
        of: impl Fn(crate::components::ComponentType) -> Option<usize>,
    ) -> crate::fx::HashSet<CellIdx> {
        (0..self.n_components() as u32)
            .map(CompIdx::new)
            .filter_map(|c| self.comp_cells(c).get(of(self.component_type(c))?).copied())
            .collect()
    }

    /// The value cell of each math, a type with an expression and its
    /// text as written (`expr`, `written`): where an exact number a reader
    /// types may be kept (ADR 0141). A `<number>`'s is a number.
    fn math_value_cells(&self) -> crate::fx::HashSet<CellIdx> {
        self.value_cells(|ty| {
            ty.prop_index("written")?;
            ty.prop_index("expr")?;
            ty.prop_index("value")
        })
    }
}
