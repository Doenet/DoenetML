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
use crate::program::SymRun;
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

    /// Requests a reader made of component `comp`, an input: refused, all
    /// in `dropped`, while `comp` is disabled (INHERITANCE-1.4, ADR 0122),
    /// else applied as [`Self::request`] applies them. Two inputs may show
    /// one cell (`$n` bound to both), so the cell alone does not say whose
    /// entry it is. A read-only document, drawn disabled throughout, still
    /// takes a reader's navigation (CORE-REQUESTS row 78).
    pub fn request_from(&mut self, comp: CompIdx, requests: &[Request]) -> TickOutcome {
        if comp.index() < self.n_components()
            && self.comp_disabled(comp)
            && !(self.read_only && self.is_navigation(requests))
        {
            return TickOutcome {
                dropped: requests.to_vec(),
                ..TickOutcome::default()
            };
        }
        self.request(requests)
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
        self.tick_and_follow(requests, groups, true, &acted)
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
        let mut out = self.tick_once(requests, groups, checked);
        // A submission's credit is recorded once its tick has settled what
        // the submitted responses earn (#3009): a tick of its own.
        let stores = self.credit_stores(&out.changed, out.rebuilt);
        if !stores.is_empty() {
            let more = self.tick_once(&stores, &[], false);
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

    /// One tick: the requests inverted and applied, and what they change
    /// recomputed.
    fn tick_once(
        &mut self,
        requests: &[Request],
        groups: &[Vec<PointRequest>],
        checked: bool,
    ) -> TickOutcome {
        let mut tick = TickOutcome::default();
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
        let inv = invert_requests(
            &self.built.program,
            &mut sym,
            &self.built.cells,
            essentials.clone(),
            &accepted,
            &finite_groups,
        );
        tick.dropped.extend(inv.dropped);
        let exact = inv.exact;
        let maths = if exact.is_empty() && inv.symbolic_leaves.is_empty() {
            Default::default()
        } else {
            self.math_value_cells()
        };
        let mut writes = inv.writes;
        // A symbolic number a number leaf wrote lands only on a math's
        // value; a `<number>` takes no math (ADR 0139, amended).
        if !inv.symbolic_leaves.is_empty() {
            writes.retain(|(cell, v)| {
                !(crate::program::symbolic_handle(*v).is_some()
                    && inv.symbolic_leaves.contains(cell)
                    && !maths.contains(cell))
            });
        }
        // An answer whose credit depends on what the tick changes was not
        // just submitted (ADR 0097).
        self.clear_just_submitted(&mut writes);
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
        if !self.built.exact.is_empty() || !exact.is_empty() {
            let new: crate::fx::FxMap<CellIdx, u32> = exact
                .into_iter()
                .filter(|(cell, _)| maths.contains(cell))
                .collect();
            for &(cell, _) in &writes {
                let old = self.built.exact.remove(&cell);
                let now = new.get(&cell).copied();
                if let Some(h) = now {
                    self.built.exact.insert(cell, h);
                }
                if old != now {
                    exact_changed.push(cell);
                }
            }
        }
        for (cell, mut value) in writes {
            // An emptied entry (the plain NaN) into a number or a text that
            // starts as the blank is the blank again, as a reload restores
            // it (#4604): an image's `aspectRatio` cleared (#4555).
            let types = &self.built.value_types;
            let defaults = &self.built.structure.essential_defaults;
            if value.is_nan()
                && crate::program::symbolic_handle(value).is_none()
                && matches!(
                    types.get(cell.index()),
                    Some(crate::program::ValueType::Number | crate::program::ValueType::Text)
                )
                && (cell.index().checked_sub(essentials.start))
                    .filter(|_| essentials.contains(&cell.index()))
                    .and_then(|k| defaults.get(k))
                    .is_some_and(|&d| crate::program::is_missing(d))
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
            for cell in self.carry_exact() {
                if !tick.changed.contains(&cell) {
                    tick.changed.push(cell);
                }
            }
            if !self.structure_settled() {
                match self.rebuild() {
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
        }
        tick
    }
}

impl Document {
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
        let node = *self.components.dast_node.get(comp.index())?;
        if node == crate::dast::NodeId::NONE {
            return None;
        }
        let id = *self.loaded.written.get(node.index())?;
        Some(self.strings.get(id))
    }

    /// The text of a literal attribute of the element a component was made
    /// from: presentation the core does not keep as state (a style number,
    /// decimals to display, a width). None for a copy, which has no
    /// element, and for an attribute holding a reference.
    pub fn attr_text(&self, comp: crate::document::CompIdx, name: &str) -> Option<String> {
        let node = *self.components.dast_node.get(comp.index())?;
        if node == crate::dast::NodeId::NONE {
            return None;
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

    /// Whether `comp` writes a `ref` attribute, as a literal or as a
    /// reference (`ref="$P"`), whether or not it names anything.
    pub(crate) fn writes_ref(&self, comp: crate::document::CompIdx) -> bool {
        let Some(&node) = self.components.dast_node.get(comp.index()) else {
            return false;
        };
        node != crate::dast::NodeId::NONE
            && (self.loaded.literal_attrs.references_ref(node)
                || self.attr_text(comp, "ref").is_some())
    }

    /// [`Self::attr_text`] of `comp`, else of the nearest of its referents
    /// that writes it: a reference is shown as its referent is, unless it
    /// says otherwise (ADR 0024), as the bridge's `attrThrough`.
    pub fn attr_through(&self, comp: crate::document::CompIdx, name: &str) -> Option<String> {
        let mut k = Some(comp);
        while let Some(at) = k {
            if let Some(text) = self.attr_text(at, name) {
                return Some(text);
            }
            k = self.components.referent(at);
        }
        None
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
    /// The value cell of each math, a type with an expression and its
    /// text as written (`expr`, `written`): where an exact number a reader
    /// types may be kept (ADR 0141). A `<number>`'s is a number.
    fn math_value_cells(&self) -> crate::fx::HashSet<CellIdx> {
        (0..self.n_components() as u32)
            .map(CompIdx::new)
            .filter_map(|c| {
                let ty = self.component_type(c);
                ty.prop_index("written")?;
                ty.prop_index("expr")?;
                self.comp_cells(c).get(ty.prop_index("value")?).copied()
            })
            .collect()
    }

    /// Exact numbers carried forward through a tick's recompute (ADR 0141):
    /// one whose number its cell no longer holds is dropped, and scalar
    /// arithmetic over cells with one computes its output's in the engine.
    /// Nothing runs while no reader has typed one.
    pub(super) fn carry_exact(&mut self) -> Vec<CellIdx> {
        use crate::program::Op;
        use crate::sym::Handle;
        let mut changed = Vec::new();
        if self.built.exact.is_empty() {
            return changed;
        }
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0);
        let engine = &mut self.math.engine;
        let cells = &self.built.cells;
        let exact = &mut self.built.exact;
        exact.retain(|c, h| {
            cells
                .get(c.index())
                .is_some_and(|&v| close(engine.evaluate(Handle::new(*h), None), v))
        });
        for ins in &self.built.program.instrs {
            let ops: Option<(char, CellIdx, Option<CellIdx>)> = match ins.op {
                Op::Add(a, b) => Some(('+', a, Some(b))),
                Op::Sub(a, b) => Some(('-', a, Some(b))),
                Op::Mul(a, b) => Some(('*', a, Some(b))),
                Op::Div(a, b) | Op::Slope(a, b) => Some(('/', a, Some(b))),
                Op::RSub(a, b) => Some(('-', b, Some(a))),
                Op::RDiv(a, b) => Some(('/', b, Some(a))),
                Op::Negate(a) | Op::NegSlope(a) => Some(('n', a, None)),
                Op::Copy(a) | Op::Shown(a) => Some(('=', a, None)),
                _ => None,
            };
            let out = ins.out;
            let Some((op, a, b)) = ops else {
                if exact.remove(&out).is_some() {
                    changed.push(out);
                }
                continue;
            };
            let any = exact.contains_key(&a) || b.is_some_and(|b| exact.contains_key(&b));
            if !any {
                if exact.remove(&out).is_some() {
                    changed.push(out);
                }
                continue;
            }
            let arg = |c: CellIdx| {
                (
                    exact.get(&c).map(|&h| Handle::new(h)),
                    cells.get(c.index()).copied().unwrap_or(f64::NAN),
                )
            };
            let h = match (op, b) {
                ('=', _) => exact.get(&a).map(|&h| Handle::new(h)),
                ('n', _) => engine.exact_arith('n', arg(a), (None, f64::NAN)),
                (op, Some(b)) => engine.exact_arith(op, arg(a), arg(b)),
                _ => None,
            };
            let v = cells.get(out.index()).copied().unwrap_or(f64::NAN);
            let now = match h {
                Some(h) if close(engine.evaluate(h, None), v) => Some(h.get()),
                _ => None,
            };
            let old = match now {
                Some(h) => exact.insert(out, h),
                None => exact.remove(&out),
            };
            // A new handle for the same math is no change.
            let same = match (old, now) {
                (Some(a), Some(b)) => {
                    a == b || engine.equals_syntax(Handle::new(a), Handle::new(b))
                }
                (None, None) => true,
                _ => false,
            };
            if !same {
                changed.push(out);
            }
        }
        changed
    }
}
