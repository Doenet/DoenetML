//! Actions (ADR 0040): a type lists its actions, each a function over a
//! read-only [`ActionView`] of the built document that returns requests,
//! and [`Document::act`] carries one out as a tick. A submit and a press
//! are actions of a fixed name.
//!
//! Follow-ups (ADR 0042): when a tick settles, each button whose
//! `triggerWhen` went from false to true, and each whose `triggerWith`
//! (or `triggerWhenObjectsClicked`, `...Focused`) names a component that
//! acted in the tick, is pressed as a tick of its own, in document order,
//! and so on from those, at most [`MAX_FOLLOW_UPS`] in all, or as many as
//! there are such buttons where that is more. A click or a
//! focus of one gesture on several objects presses each once
//! ([`Gesture`]).

use crate::fx::{HashMap, HashSet};
use crate::order::InOrder as _;
use crate::program::ValueType;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::Arc;

use super::{Built, Child, CompIdx, Document};
use crate::build::ScopeId;
use crate::components::{ActionDecl, AttrKind, Event, StructureKind};
use crate::dast::NodeId;
use crate::index::CellIdx;
use crate::limits::{MAX_FOLLOW_UPS, MAX_PRESSES};
use crate::tick::invert::PointRequest;
use crate::tick::{Request, TickOutcome};
use math_expressions::Expr;

/// A component as it is known across a rebuild, which numbers the
/// components anew: its element and the scope it was made in, and for one
/// the compile made (a list's row, ADR 0041; a `$ref` child), its place
/// under the nearest component that has an element (0 for one that has).
pub(crate) type Key = (NodeId, ScopeId, u64);

/// The reader's latest gesture (#3346). A viewer hands one pointer event to
/// every object under the pointer, so a click on a label lying over a
/// polygon arrives as a click on each; both carry the gesture's id, and
/// what waits on both is pressed for the first alone. Gestures come one
/// after another, so only the latest is remembered.
#[derive(Debug, Clone, Default)]
pub(super) struct Gesture {
    id: Option<f64>,
    /// What it pressed, and by which event of it.
    pressed: RefCell<HashSet<(Key, Event)>>,
    /// Whether the event being carried out is of it: what a button it
    /// pressed sets off is not.
    now: bool,
}

/// How deep one action may call another's (`<callAction>` naming a
/// `<triggerSet>` naming a `<callAction>`...): a chain that deep is a
/// cycle, and stops.
pub(crate) const MAX_ACTION_DEPTH: u32 = 16;

/// The base of an input's edit when it has none: no value is it, neither
/// an id nor a handle, nor a number an input bound to one shows. A whole
/// number, which saved state gives back exactly.
pub(crate) const NO_EDIT: f64 = -9_007_199_254_740_991.0;

/// What an action function reads of the built document: one component's
/// props, children and target, and another component's action. It writes
/// nothing; what it returns is the requests it makes.
pub struct ActionView<'d> {
    doc: &'d Document,
    comp: CompIdx,
    depth: u32,
    /// Every action carried out in this call, its own and those it called,
    /// with what each is to a component waiting on it.
    fired: &'d RefCell<Vec<(CompIdx, Event)>>,
    /// The expressions and texts the actions in this call ask for, each for
    /// a math or a text cell (ADR 0118): stored when the call is done, each
    /// then a request for its handle or its id.
    math: &'d RefCell<Vec<(CellIdx, Made)>>,
    /// The components whose call the one they called refused
    /// ([`ActionDecl::only_if`]), with the action's name.
    refused: &'d RefCell<Vec<(CompIdx, &'static str)>>,
}

/// What an action call collects: the actions carried out, the
/// expressions asked for, and the calls refused.
type Collected = (
    RefCell<Vec<(CompIdx, Event)>>,
    RefCell<Vec<(CellIdx, Made)>>,
    RefCell<Vec<(CompIdx, &'static str)>>,
);

/// What an action asks a cell to hold, before it is stored.
enum Made {
    Math(Expr),
    Text(String),
}

/// Where an action call collects them.
type Sinks<'a> = (
    &'a RefCell<Vec<(CompIdx, Event)>>,
    &'a RefCell<Vec<(CellIdx, Made)>>,
    &'a RefCell<Vec<(CompIdx, &'static str)>>,
);

impl ActionView<'_> {
    /// The current value of prop `prop` (a position in the type's table).
    pub fn value(&self, prop: usize) -> f64 {
        self.doc.cells[self.doc.comp_cells(self.comp)[prop].index()]
    }

    /// What a submission takes of response prop `prop`
    /// (`Document::submitted_value`).
    pub fn submitted_value(&self, prop: usize) -> f64 {
        self.doc
            .submitted_value(self.doc.comp_cells(self.comp)[prop])
    }

    /// The text a text prop holds, or "" when it holds none.
    pub fn text(&self, prop: usize) -> String {
        self.doc.text_value(self.doc.comp_cells(self.comp)[prop])
    }

    /// Whether prop `prop` is a math cell, holding an expression's handle
    /// rather than a number.
    pub fn holds_math(&self, prop: usize) -> bool {
        let cell = self.doc.comp_cells(self.comp)[prop];
        self.doc.value_types[cell.index()] == crate::program::ValueType::Math
    }

    /// The expression math prop `prop` holds: none when it holds none (a
    /// number, NaN).
    pub(crate) fn math(&self, prop: usize) -> Option<&Expr> {
        let cell = self.doc.comp_cells(self.comp)[prop];
        let v = self.doc.cells[cell.index()];
        (self.holds_math(prop) && !v.is_nan())
            .then(|| self.doc.math.engine.expr(crate::sym::Handle::from_value(v)))
    }

    /// Whether `a` and `b`, values of math props or parsed, are the same
    /// expression as written; no expression is a blank (INTERACTION-1.8).
    pub(crate) fn same_math(&self, a: f64, b: f64) -> bool {
        let blank = |v: f64| {
            v.is_nan()
                || *self.doc.math.engine.expr(crate::sym::Handle::from_value(v)) == Expr::Blank
        };
        a.to_bits() == b.to_bits() || (blank(a) && blank(b))
    }

    /// A request for expression `e` on math prop `prop` of the component,
    /// which must be one an action may write, as [`Self::request`]'s: the
    /// expression is stored when the action is done (ADR 0118).
    pub(crate) fn request_math(&self, prop: usize, e: Expr) {
        let cells = self.doc.comp_cells(self.comp);
        debug_assert!(
            self.doc
                .component_type(self.comp)
                .is_input_prop(cells.len(), prop),
            "an action requests only what an action or a renderer may write"
        );
        self.math.borrow_mut().push((cells[prop], Made::Math(e)));
    }

    /// A request for `text` on text prop `prop` of the component, as
    /// [`Self::request_math`]'s.
    pub(crate) fn request_text(&self, prop: usize, text: String) {
        self.request_text_of(self.comp, prop, text);
    }

    /// [`Self::request_text`] on text prop `prop` of component `comp`, as
    /// [`Self::request_of`]'s.
    pub(crate) fn request_text_of(&self, comp: CompIdx, prop: usize, text: String) {
        let cell = self.doc.comp_cells(comp)[prop];
        self.math.borrow_mut().push((cell, Made::Text(text)));
    }

    /// In place of what `requests` ask of math prop `prop` of component
    /// `comp`, expression `e`: a number an `<updateValue>` writes as what is
    /// typed in a math input (#3592), stored as [`Self::request_math`]'s.
    pub(crate) fn instead_as_math(
        &self,
        comp: CompIdx,
        prop: usize,
        e: Expr,
        requests: &mut Vec<Request>,
    ) {
        let cell = self.doc.comp_cells(comp)[prop];
        requests.retain(|r| r.cell != cell);
        self.math.borrow_mut().push((cell, Made::Math(e)));
    }

    /// A request for `value` on prop `prop` of the component, which must be
    /// one an action may write: marked `written_by_action` or
    /// `interactive` (ADR 0018).
    pub fn request(&self, prop: usize, value: f64) -> Request {
        let cells = self.doc.comp_cells(self.comp);
        debug_assert!(
            self.doc
                .component_type(self.comp)
                .is_input_prop(cells.len(), prop),
            "an action requests only what an action or a renderer may write"
        );
        Request {
            cell: cells[prop],
            value,
        }
    }

    /// The component's children, in order.
    pub fn children(&self) -> impl Iterator<Item = CompIdx> + '_ {
        self.children_of(self.comp)
    }

    /// What the component holds, in order ([`Document::each_held`]).
    pub(crate) fn held(&self) -> Vec<CompIdx> {
        let mut held = Vec::new();
        self.doc.each_held(self.comp, &mut |k| held.push(k));
        held
    }

    /// Another component's children, in order: a `<parsons>` reaches the
    /// blocks of an `<anyOrder>` in it.
    pub fn children_of(&self, comp: CompIdx) -> impl Iterator<Item = CompIdx> + '_ {
        self.doc.children(comp).filter_map(|k| match k {
            Child::Component(k) => Some(k),
            Child::Text(_) => None,
        })
    }

    /// The current value of prop `prop` (a position in its type's table) of
    /// another component, `comp`.
    pub fn value_of(&self, comp: CompIdx, prop: usize) -> f64 {
        self.doc.cells[self.doc.comp_cells(comp)[prop].index()]
    }

    /// The cell behind prop `prop` of component `comp`: one an extend
    /// shares with its source.
    pub(crate) fn cell_of(&self, comp: CompIdx, prop: usize) -> crate::CellIdx {
        self.doc.comp_cells(comp)[prop]
    }

    /// A request for `value` on prop `prop` of another component, `comp`,
    /// which must be one an action may write, as [`Self::request`]'s: a
    /// choice input that selects several writes its choices' flags.
    pub fn request_of(&self, comp: CompIdx, prop: usize, value: f64) -> Request {
        let cells = self.doc.comp_cells(comp);
        debug_assert!(
            self.doc
                .component_type(comp)
                .is_input_prop(cells.len(), prop),
            "an action requests only what an action or a renderer may write"
        );
        Request {
            cell: cells[prop],
            value,
        }
    }

    /// The component that holds component `comp`, if any.
    pub fn parent_of(&self, comp: CompIdx) -> Option<CompIdx> {
        self.doc.parent(comp)
    }

    /// The type of component `comp`.
    pub fn type_of(&self, comp: CompIdx) -> crate::components::ComponentType {
        self.doc.component_type(comp)
    }

    /// The component acting.
    pub fn comp(&self) -> CompIdx {
        self.comp
    }

    /// The component the component is a reference to or an extend of, if
    /// any.
    pub fn referent(&self) -> Option<CompIdx> {
        self.doc.referent(self.comp)
    }

    /// The component `comp` is a reference to or an extend of, if any.
    pub fn referent_of(&self, comp: CompIdx) -> Option<CompIdx> {
        self.doc.referent(comp)
    }

    /// The current values of named sequence `i` of another component,
    /// `comp`, as [`Self::sequence`]'s.
    pub fn sequence_of(&self, comp: CompIdx, i: usize) -> Vec<f64> {
        let cells = self.doc.comp_cells(comp);
        self.doc
            .component_type(comp)
            .sequence_slots(cells.len(), i)
            .map(|pi| self.doc.cells[cells[pi].index()])
            .collect()
    }

    /// The requests that mirror the component's points, its list prop
    /// `list`, across the vertical line through their mean, as the current
    /// core's `reflectPolygon`: of a rigid shape, on the points it holds
    /// rigid, since its own inverse only moves and turns it. None while a
    /// coordinate has no number.
    pub fn mirror(&self, list: &str) -> Vec<Request> {
        use crate::program::VecOp;
        let doc = self.doc;
        // Of a shape over a repeat's points, whose list is one value, each
        // iteration's point's (#4852).
        let cells = match doc.component_type(self.comp).def().item {
            Some(item) => (self.children())
                .filter(|&k| doc.component_type(k) == item.ty)
                .filter_map(|k| Some([doc.prop_cells(k, "x")?, doc.prop_cells(k, "y")?]))
                .flat_map(|[x, y]| [x[0], y[0]])
                .collect(),
            None => doc.prop_cells(self.comp, list).unwrap_or_default(),
        };
        let value = |c: CellIdx| doc.cells[c.index()];
        if cells.is_empty() || cells.iter().any(|&c| !value(c).is_finite()) {
            return Vec::new();
        }
        let xs: Vec<f64> = cells.iter().step_by(2).map(|&c| value(c)).collect();
        let mean = xs.iter().sum::<f64>() / xs.len() as f64;
        // What a shape's output holds rigid, its input of the same place,
        // through each shape that extends another.
        // One a `fixed` holds takes no request, there as here.
        let program = &doc.program;
        let beneath = |mut c: CellIdx| {
            while !program.holds.holds(c, &doc.cells)
                && let Some(p) = program.producer_of(c)
                && let instr = &program.instrs[p.index()]
                && let Some(VecOp::Shape { .. }) = program.vec_op(&instr.op)
                && let k = c.index() - instr.out.index()
                && let Some(input) = program.needs(c).inputs().nth(k)
            {
                c = input;
            }
            c
        };
        cells
            .iter()
            .enumerate()
            .map(|(k, &c)| Request {
                cell: beneath(c),
                value: if k % 2 == 0 {
                    2.0 * mean - value(c)
                } else {
                    value(c)
                },
            })
            .collect()
    }

    /// A request the tick refuses, on a cell the document has not: an
    /// action whose write nothing can take, which changes nothing and says
    /// so (ACTIONS-1.4).
    pub fn refused(&self) -> Request {
        Request {
            cell: CellIdx::new(u32::MAX),
            value: f64::NAN,
        }
    }

    /// The text a text value `v` names, "" for none.
    pub fn text_of_value(&self, v: f64) -> String {
        self.doc.text_of(v).unwrap_or_default().to_string()
    }

    /// The component of type `ty` whose prop `of` is the cell the
    /// component's prop `prop` aliases: what an `<updateValue>`'s target
    /// names (#3770). Looked for at the action, among every component.
    pub fn owner_of(
        &self,
        prop: usize,
        ty: crate::components::ComponentType,
        of: usize,
    ) -> Option<CompIdx> {
        let cell = self.doc.comp_cells(self.comp)[prop];
        (0..self.doc.n_components() as u32)
            .map(CompIdx::new)
            .find(|&k| {
                self.doc.component_type(k) == ty && self.doc.comp_cells(k).get(of) == Some(&cell)
            })
    }

    /// The current values of named sequence `i` of the component
    /// ([`crate::components::ComponentType::sequence_slots`]).
    pub fn sequence(&self, i: usize) -> Vec<f64> {
        let cells = self.doc.comp_cells(self.comp);
        self.doc
            .component_type(self.comp)
            .sequence_slots(cells.len(), i)
            .map(|pi| self.doc.cells[cells[pi].index()])
            .collect()
    }

    /// Requests copying named sequence `from` of the component into named
    /// sequence `to`, entry by entry, which must be one an action writes
    /// ([`crate::components::ListProp::written`]): what an answer's submit
    /// records of a list response.
    pub fn copy_sequence(&self, from: usize, to: usize) -> Vec<Request> {
        let n = self.doc.comp_cells(self.comp).len();
        let ty = self.doc.component_type(self.comp);
        ty.sequence_slots(n, from)
            .zip(ty.sequence_slots(n, to))
            .map(|(f, t)| self.request(t, self.value(f)))
            .collect()
    }

    /// The request writing entry `k` of named sequence `i` of the
    /// component, which must be one an action writes
    /// ([`crate::components::ListProp::written`]).
    pub fn request_sequence(&self, i: usize, k: usize, value: f64) -> Request {
        let n = self.doc.comp_cells(self.comp).len();
        let pi = self
            .doc
            .component_type(self.comp)
            .sequence_slots(n, i)
            .nth(k)
            .expect("an entry of the sequence");
        self.request(pi, value)
    }

    /// The components under the component, in document order, whose type
    /// lists the action `name`, not looking inside one (an answer's
    /// descendants: ADR 0097).
    pub fn descendants_acting(&self, name: &str) -> Vec<CompIdx> {
        let mut out = Vec::new();
        let mut stack: Vec<CompIdx> = self.children().collect();
        stack.reverse();
        while let Some(c) = stack.pop() {
            if self.doc.action(c, name).is_some() {
                out.push(c);
                continue;
            }
            let at = stack.len();
            stack.extend(self.doc.children(c).filter_map(|k| match k {
                Child::Component(k) => Some(k),
                Child::Text(_) => None,
            }));
            stack[at..].reverse();
        }
        out
    }

    /// Whether response `r` holds something entered (ANSWERS-1.9): a math
    /// not wholly blank, a list input's with an entry, a text not empty; a
    /// boolean always does. For an answer graded by `hand`, a matrix of
    /// blanks holds none either (#5825).
    pub(crate) fn holds_entry(&self, r: CompIdx, hand: bool) -> bool {
        use crate::program::ValueType;
        let Some(submit) = self.doc.component_type(r).def().submit else {
            return false;
        };
        let live = self.doc.comp_cells(r)[submit.response];
        match self.doc.value_types[live.index()] {
            ValueType::Number => true,
            ValueType::Text => !self.doc.text_value(live).trim().is_empty(),
            ValueType::Math => {
                let v = self.doc.submitted_value(live);
                let engine = &self.doc.math.engine;
                let h = crate::sym::Handle::from_value(v);
                !v.is_nan() && engine.list_count(h) > 0 && !(hand && engine.is_blank_matrix(h))
            }
        }
    }

    /// The responses below the component that are not its children: an
    /// answer's in the iterations of a `<repeat>` in it (ANSWERS-1.2), in
    /// order.
    pub fn responses_below(&self) -> Vec<CompIdx> {
        let mut out = Vec::new();
        let mut todo: Vec<CompIdx> = self.children().collect();
        todo.reverse();
        while let Some(c) = todo.pop() {
            let mut kids: Vec<CompIdx> = self
                .doc
                .children(c)
                .filter_map(|k| match k {
                    Child::Component(k) => Some(k),
                    Child::Text(_) => None,
                })
                .collect();
            for &k in &kids {
                if self
                    .doc
                    .component_type(k)
                    .plays(crate::components::Role::Response)
                {
                    out.push(k);
                }
            }
            kids.reverse();
            todo.extend(kids);
        }
        out
    }

    /// Whether the component is disabled (ADR 0122).
    pub fn disabled(&self) -> bool {
        self.doc.comp_disabled(self.comp)
    }

    /// Whether its prop `prop` is state a request writes, not a value
    /// computed from others.
    pub fn is_state(&self, prop: usize) -> bool {
        self.doc.is_essential(self.doc.comp_cells(self.comp)[prop])
    }

    /// Whether what holds the component (its `fixed`) refuses a request on
    /// its prop `prop` now.
    pub fn holds(&self, prop: usize) -> bool {
        self.doc.is_held(self.doc.comp_cells(self.comp)[prop])
    }

    /// The component its `target` names (a `Component` attribute), when
    /// that resolved to one; of each case's, the one shown, and
    /// none in a case that isn't, which the current core has not made.
    ///
    /// A bare reference to a button (`$ca`) is that button (ACTIONS-2.2),
    /// and has the target of the one it shows.
    pub fn target(&self) -> Option<CompIdx> {
        self.doc.target_of(self.comp)
    }

    /// The requests `comp`'s action `name` makes, with no arguments: none
    /// when its type lists no such action.
    pub fn act(&self, comp: CompIdx, name: &str) -> Vec<Request> {
        self.doc
            .run_action(
                comp,
                name,
                &[],
                self.depth + 1,
                true,
                (self.fired, self.math, self.refused),
            )
            .unwrap_or_default()
    }

    /// The id of `text` in the document's strings, as a text cell's value
    /// (the letters an animation steps to); None when the document has no
    /// such string: an action makes no string.
    pub fn text_id(&self, text: &str) -> Option<f64> {
        let built = &self.doc.built;
        if let Some(ids) = &built.interned {
            return ids.get(text).map(|id| id.to_value());
        }
        crate::dast::StrId::below(built.strings.len())
            .find(|&i| built.strings.get(i) == text)
            .map(|i| i.to_value())
    }

    /// The requests `comp`'s action `name` makes with `args` (a
    /// paginator's page): none when its type lists no such action.
    pub fn act_with(&self, comp: CompIdx, name: &str, args: &[f64]) -> Vec<Request> {
        if let Some(action) = self.doc.action(comp, name)
            && self.doc.refuses(comp, action)
        {
            self.refused.borrow_mut().push((self.comp, action.name));
        }
        self.doc
            .run_action(
                comp,
                name,
                args,
                self.depth + 1,
                true,
                (self.fired, self.math, self.refused),
            )
            .unwrap_or_default()
    }

    /// [`Self::attr_through_of`] the component itself.
    pub fn attr_through(&self, name: &str) -> Option<String> {
        self.attr_through_of(self.comp, name)
    }

    /// Attribute `name` of component `comp` as written, else as the
    /// nearest of its referents writes it ([`Document::attr_through`]).
    pub fn attr_through_of(&self, comp: CompIdx, name: &str) -> Option<String> {
        self.doc.attr_through(comp, name)
    }
}

/// Actions: what a type lists, carried out as one tick.
impl Document {
    /// The component `comp`'s `target` names ([`ActionView::target`]).
    fn target_of(&self, comp: CompIdx) -> Option<CompIdx> {
        let shown = std::iter::successors(Some(comp), |&c| self.referent(c));
        // One an index from cells chooses (`$r[$i].t`), as it is now.
        let chosen = |c: CompIdx| {
            (self.components.chosen_links.iter())
                .filter(move |&&(of, attr, _)| {
                    let attributes = self.component_type(of).def().attributes;
                    of == c && attributes[attr as usize].kind == AttrKind::Component
                })
                .map(|(.., chosen)| chosen)
        };
        let named = (shown.take(64))
            .find(|&c| self.components.targets(c).next().is_some() || chosen(c).next().is_some())?;
        (self.components.targets(named))
            .chain(chosen(named).filter_map(|chosen| self.chosen_now(chosen)))
            .find(|&t| self.shown_to_copy(t))
    }

    /// The action of `comp`'s type called `name`, matched without regard
    /// to case.
    pub fn action(&self, comp: CompIdx, name: &str) -> Option<&'static ActionDecl> {
        self.component_type(comp)
            .def()
            .actions
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(name))
    }

    /// Carry out `comp`'s action `name` with `args`, as one tick: the
    /// requests it makes are inverted and applied as a request's are, on
    /// any cell an action may write. Nothing happens when its type lists
    /// no such action.
    pub fn act(&mut self, comp: CompIdx, name: &str, args: &[f64]) -> TickOutcome {
        self.act_at(comp, name, args, 0, true)
    }

    /// [`Self::act`], the action run at `depth`: 0 for what a reader does,
    /// which a disabled component refuses; 1 for the document's own act
    /// on it (entering an edit, SAVING-2.4), which it doesn't. Without
    /// `checked`, whether it is disabled was decided before (a child of a
    /// `<triggerSet>`, ACTIONS-2.1), and isn't asked again.
    fn act_at(
        &mut self,
        comp: CompIdx,
        name: &str,
        args: &[f64],
        depth: u32,
        checked: bool,
    ) -> TickOutcome {
        if comp.index() >= self.n_components() {
            return TickOutcome::default();
        }
        if let Some(presses) = self.pressed_in_turn(comp, name, 0) {
            return self.press_in_turn(comp, presses, checked);
        }
        let (fired, math, refused): Collected = Default::default();
        let sinks = (&fired, &math, &refused);
        let Some(requests) = self.run_action(comp, name, args, depth, checked, sinks) else {
            return TickOutcome::default();
        };
        let refusals = self.refusals(refused);
        let requests = self.with_math(requests, math);
        let fired = fired.into_inner();
        let requests = self.counted_together(requests, &fired);
        // What an input enters (`updateValue`), as a request from it is.
        if self.component_type(comp).is_input() {
            self.entered_in = self.sliders_bound_beside(comp);
        }
        if let Some(edit) = self.edit_cell(comp)
            && requests.iter().any(|r| r.cell == edit)
        {
            self.editing = Some(self.key(comp));
        }
        // Read before the tick, which may rebuild and number the
        // components anew.
        let warns = self.component_type(comp).def().flags.warns_when_dropped;
        let node = self.components.dast_node[comp.index()];
        self.in_gesture(comp, name, args);
        let mut out = self.tick_and_follow(&requests, &[], false, &fired);
        self.entered_in.clear();
        self.gesture.now = false;
        out.refusals.extend(refusals);
        // An `<updateValue>` whose write its target can't take changes
        // nothing, which the call's update says (ACTIONS-1.4,
        // `doenet-w0223`), each time, whatever the load said: a refusal is
        // no diagnostic (step D, #5179). A read-only document drops every
        // write, which is no fault of the target.
        if warns && !self.read_only && !out.dropped.is_empty() && !self.error_within(node) {
            // A list whose entry has another dimension than the new
            // value's: that entry named (INTERACTION-1.6, #4120).
            let message = match self.entry_of_other_dimension(&out.dropped) {
                Some((k, has, given)) => format!(
                    "this <updateValue> changes nothing: entry {k} of its target has {has} coordinate{}, and the new value's entry {k} has {given}; an entry from elsewhere keeps its dimension, so no entry is set",
                    if has == 1 { "" } else { "s" }
                ),
                None => "this <updateValue> changes nothing: its target can't take the new value (a list of another count whose entries come from elsewhere, a computed or fixed list, or a value its type can't hold)".into(),
            };
            out.refusals.push(crate::tick::Refusal {
                component: Some(comp),
                node: (node != NodeId::NONE).then_some(node),
                reason: crate::tick::RefusalReason::ChangedNothing,
                code: "doenet-w0223",
                message,
                args: Default::default(),
            });
        }
        out
    }

    /// Note the gesture `comp`'s action `name` is of: a click or a focus
    /// takes its id as its argument, and one with none (a key's) is of no
    /// gesture.
    fn in_gesture(&mut self, comp: CompIdx, name: &str, args: &[f64]) {
        let event = self.action(comp, name).map(|a| a.event);
        let id = match (event, args) {
            (Some(Event::Click | Event::Focus), [id, ..]) if !id.is_nan() => *id,
            _ => return,
        };
        if self.gesture.id != Some(id) {
            self.gesture = Gesture {
                id: Some(id),
                ..Gesture::default()
            };
        }
        self.gesture.now = true;
    }

    /// Whether the gesture an `event` is of, if any, pressed `c` by such an
    /// event already; if not, it has now.
    fn pressed_by_gesture(&self, c: CompIdx, event: Event) -> bool {
        self.gesture.now
            && matches!(event, Event::Click | Event::Focus)
            && !(self.gesture.pressed.borrow_mut()).insert((self.key(c), event))
    }

    /// The first entry, its count of coordinates and the new value's, of a
    /// dropped write of a list to a list of as many entries where the two
    /// differ: which entry kept its dimension. None for any other.
    fn entry_of_other_dimension(&mut self, dropped: &[Request]) -> Option<(usize, usize, usize)> {
        for r in dropped {
            if self.value_types.get(r.cell.index()) != Some(&ValueType::Math) {
                continue;
            }
            let held = self.cells.get(r.cell.index()).copied()?;
            let engine = &mut self.math.engine;
            // Each an entry of its own, a tuple among them: a list's items,
            // or a tuple of tuples as a new value reads.
            let mut points = |v: f64| {
                let h = crate::sym::Handle::from_value(v);
                (v >= 0.0 && v.fract() == 0.0 && (engine.is_list(v) || engine.has_entries(h)))
                    .then(|| engine.entries(h))
                    .flatten()
                    .filter(|xs| xs.iter().any(|&x| engine.has_entries(x)))
            };
            let (Some(given), Some(held)) = (points(r.value), points(held)) else {
                continue;
            };
            if given.len() != held.len() {
                continue;
            }
            for (k, (&a, &b)) in given.iter().zip(&held).enumerate() {
                let (a, b) = (engine.count(a), engine.count(b));
                if a != b {
                    return Some((k + 1, b, a));
                }
            }
        }
        None
    }

    /// Whether a load error sits at `node` or inside it (its target, a
    /// path naming nothing): what the click can't do was said at load,
    /// and a click adds nothing (ADR 0013, #3854).
    fn error_within(&self, node: NodeId) -> bool {
        node != NodeId::NONE
            && self
                .loaded
                .error_chains
                .iter()
                .any(|(_, chain, _)| chain.contains(&node))
    }

    /// A tick, and its follow-ups (ADR 0042): each button the tick
    /// pressed, by a condition's rise or by acting on what it waits on
    /// (`fired`, the actions the tick carried out), pressed as a tick of
    /// its own in document order, then theirs, a bounded number.
    /// Their outcomes fold into the first's.
    pub(super) fn tick_and_follow(
        &mut self,
        requests: &[Request],
        groups: &[Vec<PointRequest>],
        checked: bool,
        fired: &[(CompIdx, Event)],
    ) -> TickOutcome {
        // A request of a handle a reclaim freed names no expression the
        // host was given (ADR 0142): a host requests only what it parsed,
        // which is held until then. It is refused.
        let freed = |doc: &Self, r: &Request| {
            let v = r.value;
            let h = match crate::program::symbolic_handle(v) {
                Some(h) => Some(h),
                None if doc.value_types.get(r.cell.index())
                    == Some(&crate::program::ValueType::Math)
                    && v >= 0.0
                    && v.fract() == 0.0 =>
                {
                    Some(v as u32)
                }
                None => None,
            };
            h.is_some_and(|h| doc.math.engine.is_freed(crate::sym::Handle::new(h)))
        };
        // The common case allocates nothing.
        let (kept, refused): (Vec<Request>, Vec<Request>) =
            if requests.iter().any(|r| freed(self, r)) {
                requests.iter().partition(|r| !freed(self, r))
            } else {
                (Vec::new(), Vec::new())
            };
        let requests = if refused.is_empty() {
            requests
        } else {
            &kept[..]
        };
        self.tick_depth += 1;
        self.math.engine.set_in_tick(true);
        let mut out = self.tick_and_follow_within(requests, groups, checked, fired);
        out.dropped.extend(refused);
        self.tick_depth -= 1;
        if self.tick_depth == 0 {
            self.follow_styles(&mut out);
            self.math.engine.set_in_tick(false);
            // A quiet point: nothing but the document holds a handle.
            self.reclaim_math();
        }
        out
    }

    /// [`Self::tick_and_follow`], within its count of depth.
    fn tick_and_follow_within(
        &mut self,
        requests: &[Request],
        groups: &[Vec<PointRequest>],
        checked: bool,
        fired: &[(CompIdx, Event)],
    ) -> TickOutcome {
        // Every request, submit, press and action comes through here. A
        // read-only document refuses them all, but for a reader's
        // navigation, which changes no work (CORE-REQUESTS row 78, as the
        // current core's `overrideReadOnly`): turning a paginator's page,
        // opening or closing a division or a hint.
        if self.read_only && !(groups.is_empty() && self.is_navigation(requests)) {
            self.drop_pending_typed();
            // Nor did what asked submit.
            self.submitters.get_mut().clear();
            return TickOutcome {
                dropped: requests.to_vec(),
                ..TickOutcome::default()
            };
        }
        let mut out = self.tick_and_follow_ups(requests, groups, checked, fired);
        // An edit typed and not entered is entered once its input can't be
        // the one being edited (SAVING-2.4): it is withheld, or a rebuild
        // withheld it or shows it again.
        let all = out.rebuilt;
        self.enter_edits(&mut out, all);
        if self.auto_submit {
            self.submit_changed(&mut out);
        }
        self.drop_pending_typed();
        out
    }

    /// Whether `requests` are a reader's navigation and nothing else, which
    /// a read-only document still takes (CORE-REQUESTS row 78): each on a
    /// paginator's `currentPage`, a hint's `open` or a division's
    /// `openState`.
    pub(super) fn is_navigation(&self, requests: &[Request]) -> bool {
        !requests.is_empty() && requests.iter().all(|r| self.is_navigation_cell(r.cell))
    }

    /// Whether `cell` is a reader's navigation ([`Self::is_navigation`]).
    pub(super) fn is_navigation_cell(&self, cell: CellIdx) -> bool {
        (0..self.n_components() as u32).map(CompIdx::new).any(|c| {
            let flags = self.component_type(c).def().flags;
            (flags.navigation || flags.collapsible)
                && ["currentPage", "open", "openState"].iter().any(|prop| {
                    self.prop_cells(c, prop)
                        .is_some_and(|cells| cells.contains(&cell))
                })
        })
    }

    /// Drop each typed text (`Document::typed_text`) no tick wrote.
    fn drop_pending_typed(&mut self) {
        if self.session.typed.has_pending() {
            Arc::make_mut(&mut self.session.typed).drop_pending();
        }
    }

    /// Under `autoSubmit`, submit each answer whose response the tick
    /// changed to other than what it last submitted, in document order,
    /// folding each submission into `out`. A submission changes what an
    /// answer submitted, not its response, so it submits nothing more,
    /// unless a follow-up of it (an `<updateValue triggerWhen>`) changes a
    /// response: that answer is submitted then, within the submission, and
    /// not again here. After a rebuild, whose cells are new, nothing is
    /// submitted. A submission's follow-up may change a response again
    /// (`<updateValue triggerWhen="$a.justSubmitted">` changing what `a`
    /// reads), so the submissions nested in one of the tick's own, at any
    /// depth, are at most `MAX_FOLLOW_UPS`, as one act's follow-ups are;
    /// past that an answer stays unsubmitted. The tick's own submissions,
    /// one per answer it changed, are not counted.
    fn submit_changed(&mut self, out: &mut TickOutcome) {
        if out.rebuilt || out.changed.is_empty() {
            return;
        }
        let outer = self.auto_submitted.is_none();
        self.submit_changed_within(out, outer);
        if outer {
            self.auto_submitted = None;
        }
    }

    /// `submit_changed`: for the tick's own submissions (`outer`), each
    /// starts a count of those nested in it; a nested one adds to it.
    fn submit_changed_within(&mut self, out: &mut TickOutcome, outer: bool) {
        let changed: HashSet<_> = out.changed.iter().copied().collect();
        let unsubmitted = |doc: &Self, a: CompIdx| {
            doc.answer_responses(a).iter().any(|&(live, submitted)| {
                changed.contains(&live)
                    && doc.submitted_value(live).to_bits() != doc.cells[submitted.index()].to_bits()
            })
        };
        let answers: Vec<CompIdx> = (0..self.n_components())
            .map(|i| CompIdx::new(i as u32))
            .filter(|&a| self.action(a, "submitAnswer").is_some())
            .filter(|&a| unsubmitted(self, a))
            .collect();
        for a in answers {
            // An earlier submission's follow-ups may have submitted it.
            if !unsubmitted(self, a) {
                continue;
            }
            if outer {
                self.auto_submitted = Some(0);
            } else {
                let n = self.auto_submitted.unwrap_or(0);
                if n == MAX_FOLLOW_UPS {
                    return;
                }
                self.auto_submitted = Some(n + 1);
            }
            let submitted = self.act(a, "submitAnswer", &[]);
            out.changed.extend(submitted.changed);
            out.dropped.extend(submitted.dropped);
            out.refusals.extend(submitted.refusals);
            out.follow_ups += submitted.follow_ups;
            // A submission whose rebuild failed says so, as its own tick
            // would (#3042).
            if submitted.rebuild_error.is_some() && !submitted.rebuilt {
                out.rebuild_error = submitted.rebuild_error.clone();
                out.failure = submitted.failure.clone();
            }
            if submitted.rebuilt {
                out.rebuilt = true;
                out.changed.clear();
                out.rebuild_passes = submitted.rebuild_passes;
                out.rebuild_error = submitted.rebuild_error;
                return;
            }
        }
    }

    /// One tick, and its follow-ups (below).
    fn tick_and_follow_ups(
        &mut self,
        requests: &[Request],
        groups: &[Vec<PointRequest>],
        checked: bool,
        fired: &[(CompIdx, Event)],
    ) -> TickOutcome {
        if self.pressed.is_empty() {
            let mut out = self.tick(requests, groups, checked);
            // The copies the tick showed are made first (ADR 0056).
            self.make_shown_copies(&mut out);
            return out;
        }
        let before = self.conditions();
        let fired = self.keyed(fired);
        let mut out = self.tick(requests, groups, checked);
        // The copies the tick showed are made before any button it pressed
        // (ADR 0056), so a button reads the copies it revealed.
        self.make_shown_copies(&mut out);
        let mut queue: VecDeque<Key> = self.follow_ups(&before, &fired).into();
        self.gesture.now = false;
        while let Some(key) = queue.pop_front() {
            // A chain in which each button is pressed once runs whole,
            // however long; a loop stops (#3016).
            if out.follow_ups as usize >= self.pressed.len().max(MAX_FOLLOW_UPS as usize) {
                break;
            }
            let Some(c) = self.pressed.iter().copied().find(|&c| self.key(c) == key) else {
                continue;
            };
            if let Some(presses) = self.pressed_in_turn(c, "trigger", 0) {
                // What waits on it is pressed in its turn (#6015).
                let tick = self.press_in_turn(c, presses, true);
                out.follow_ups += 1 + tick.follow_ups;
                fold(&mut out, tick);
                continue;
            }
            let before = self.conditions();
            let (acted, math, refused): Collected = Default::default();
            let sinks = (&acted, &math, &refused);
            // A read-only document, drawn disabled throughout, presses a
            // button its navigation triggers only for more navigation: an
            // action that opens a hint acts, and what changes work is not
            // done (CORE-REQUESTS row 78, #4367).
            let checked = !self.read_only;
            let Some(requests) = self.run_action(c, "trigger", &[], 0, checked, sinks) else {
                continue;
            };
            out.refusals.extend(self.refusals(refused));
            let requests = self.with_math(requests, math);
            if self.read_only && !self.is_navigation(&requests) {
                continue;
            }
            let acted = acted.into_inner();
            let requests = self.counted_together(requests, &acted);
            let acted = self.keyed(&acted);
            let mut tick = self.tick(&requests, &[], false);
            self.make_shown_copies(&mut tick);
            out.follow_ups += 1;
            fold(&mut out, tick);
            queue.extend(self.follow_ups(&before, &acted));
        }
        out
    }

    /// What `comp`'s action `name` presses, by key, each with the action of
    /// it, in a tick of its own (ACTIONS-2.1): what each does sees what the
    /// one before it did. A `<triggerSet>` presses its children, and a
    /// `<callAction>` of one presses that set (#6022), as does one of
    /// another such call. None for any other action.
    fn pressed_in_turn(&self, comp: CompIdx, name: &str, depth: u32) -> Option<Vec<(Key, String)>> {
        let ty = self.component_type(comp);
        let named = |names: &[&str]| names.iter().any(|n| name.eq_ignore_ascii_case(n));
        if ty.def().flags.presses_in_turn && named(&["trigger", "triggerActions"]) {
            let mut pressed = Vec::new();
            self.each_held(comp, &mut |k| {
                pressed.push((self.key(k), "trigger".to_string()));
            });
            return Some(pressed);
        }
        if !ty.adds_children() || !named(&["trigger", "callAction"]) || depth > MAX_ACTION_DEPTH {
            return None;
        }
        let action = self.attr_through(comp, "actionName")?.trim().to_string();
        let target = self.target_of(comp)?;
        self.pressed_in_turn(target, &action, depth + 1)?;
        Some(vec![(self.key(target), action)])
    }

    /// Each component `comp` holds, in order: its children, and in place of
    /// a group, a repeat or a conditional what that shows now
    /// (PLACEMENT-1.2).
    fn each_held(&self, comp: CompIdx, held: &mut dyn FnMut(CompIdx)) {
        for k in self.children(comp) {
            let Child::Component(k) = k else { continue };
            match self.component_type(k).structure_kind() {
                None => held(k),
                Some(StructureKind::Gate { active })
                    if self.cells[self.comp_cells(k)[active].index()] == 0.0 => {}
                Some(_) => self.each_held(k, held),
            }
        }
    }

    /// The component with key `key` now, if there is one.
    pub(super) fn find_key(&self, key: Key) -> Option<CompIdx> {
        CompIdx::below(self.n_components()).find(|&c| self.key(c) == key)
    }

    /// Press `comp`, a `<triggerSet>` or a call of one: each of `presses` in
    /// turn, as a tick of its own with its follow-ups, found again by key
    /// after the one before (which may rebuild); then what waits on `comp`
    /// itself. A disabled one presses nothing, and fires nothing that waits
    /// on it, unless that was `checked` before; which of `presses` are
    /// disabled is decided before any runs, so one that a press before it
    /// disables still runs (ACTIONS-2.1, ADR 0122).
    fn press_in_turn(
        &mut self,
        comp: CompIdx,
        presses: Vec<(Key, String)>,
        checked: bool,
    ) -> TickOutcome {
        let own = self.key(comp);
        let mut out = TickOutcome::default();
        // A read-only document is drawn disabled throughout: each child's
        // press is then dropped unless it is a reader's navigation
        // (`tick_and_follow`, CORE-REQUESTS row 78).
        let disabled = |c: CompIdx| !self.read_only && self.comp_disabled(c);
        // One that calls itself, or is chained to itself, goes on until a
        // value disables it, or as deep as a call goes.
        if checked && disabled(comp) || self.presses_open >= MAX_FOLLOW_UPS {
            return out;
        }
        let enabled: Vec<(Key, String)> = presses
            .into_iter()
            .filter(|&(key, _)| self.find_key(key).is_some_and(|c| !disabled(c)))
            .collect();
        if self.presses_open == 0 {
            self.presses_made = 0;
        }
        self.presses_open += 1;
        for (key, name) in enabled {
            let Some(c) = self.find_key(key) else {
                continue;
            };
            if self.action(c, &name).is_none() || self.presses_made >= MAX_PRESSES {
                continue;
            }
            self.presses_made += 1;
            let tick = self.act_at(c, &name, &[], 0, false);
            out.follow_ups += tick.follow_ups;
            fold(&mut out, tick);
        }
        if let Some(c) = self.find_key(own) {
            let tick = self.tick_and_follow(&[], &[], false, &[(c, Event::Act)]);
            out.follow_ups += tick.follow_ups;
            fold(&mut out, tick);
        }
        self.presses_open -= 1;
        out
    }

    /// The input that owns `cell`: the component holding it, or the
    /// nearest of its ancestors that is an input (a matrix input's box is
    /// its matrix input's), which a renderer shows a message at.
    fn input_owning(&self, cell: crate::CellIdx) -> Option<CompIdx> {
        use crate::components::Needs;
        let owner =
            CompIdx::below(self.n_components()).find(|&c| self.comp_cells(c).contains(&cell))?;
        let mut c = Some(owner);
        while let Some(k) = c {
            if matches!(self.component_type(k).def().needs, Some(Needs::Label)) {
                return Some(k);
            }
            c = self.parent(k);
        }
        Some(owner)
    }

    /// Record on `out` the rebuild that failed with `error`, refusing
    /// `refused`: its error, and the refusal or the failure it is.
    pub(crate) fn refuse(
        &self,
        out: &mut crate::TickOutcome,
        error: &crate::Error,
        refused: &[Request],
    ) {
        match self.rebuild_failure(error, refused) {
            Ok(refusal) => out.refusals.push(refusal),
            Err(failure) => out.failure = Some(failure),
        }
        out.rebuild_error = Some(error.to_string());
    }

    /// The input of the first of `refused` that has one.
    fn refused_input(&self, refused: &[Request]) -> Option<CompIdx> {
        refused.iter().find_map(|r| self.input_owning(r.cell))
    }

    /// A rebuild that failed with `error`, at the input of the first of
    /// `refused`, the requests it dropped (#3042): a refusal when the change
    /// asked for more than the core builds (the document goes on as it
    /// was), else a failure, which is a core bug.
    pub(crate) fn rebuild_failure(
        &self,
        error: &crate::Error,
        refused: &[Request],
    ) -> Result<crate::tick::Refusal, crate::tick::Failure> {
        let input = self.refused_input(refused);
        let node = input
            .map(|c| self.components.dast_node[c.index()])
            .filter(|n| !n.is_none());
        let message = format!("A change was refused, and the document was left as it was: {error}");
        match error {
            crate::Error::TooLarge(_) => Ok(crate::tick::Refusal {
                component: input,
                node,
                reason: crate::tick::RefusalReason::TooLarge,
                code: error.code(),
                message,
                // Its entry says that nothing changed.
                args: crate::diagnostics::texts(vec![("reason", "change".to_string())]),
            }),
            _ => Err(crate::tick::Failure {
                code: error.code(),
                message,
                node,
            }),
        }
    }

    /// The inputs `requests` change, each as having acted (ADR 0094, a
    /// student's change of an input is the input's action): the component
    /// owning a requested cell whose value the request changes, or the
    /// input that owns it (a matrix input's box, a fraction input's).
    /// None when nothing waits on an event.
    pub(super) fn inputs_changed(&self, requests: &[Request]) -> Vec<(CompIdx, Event)> {
        use crate::components::Needs;
        if self.pressed.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for r in requests {
            // A cell the document has not is refused by the tick.
            let Some(&have) = self.cells.get(r.cell.index()) else {
                continue;
            };
            if have.to_bits() == r.value.to_bits() || (have.is_nan() && r.value.is_nan()) {
                continue;
            }
            let owner =
                CompIdx::below(self.n_components()).find(|&c| self.comp_cells(c).contains(&r.cell));
            // What is being typed is no entry: an input acts when a value
            // is entered, not on each keystroke (ACTIONS-2.1).
            if let Some(o) = owner
                && let Some(at) = self.comp_cells(o).iter().position(|&x| x == r.cell)
                && let Some(def) = self.component_type(o).prop_defs().get(at)
                && (def.name.starts_with("immediate") || def.name.starts_with("raw"))
            {
                continue;
            }
            let mut c = owner;
            while let Some(k) = c {
                if matches!(self.component_type(k).def().needs, Some(Needs::Label)) {
                    out.push((k, Event::Act));
                    break;
                }
                c = self.parent(k);
            }
        }
        out.order_by_key(|&(c, _)| c);
        out.dedup();
        out
    }

    /// A component's key across rebuilds.
    pub(super) fn key(&self, c: CompIdx) -> Key {
        let scope = self.components.scope[c.index()];
        let (mut k, mut place, mut width) = (c, 0u64, 1u64);
        while self.components.dast_node[k.index()] == NodeId::NONE {
            let Some(parent) = self.parent(k) else { break };
            let at = self
                .children(parent)
                .position(|ch| matches!(ch, Child::Component(x) if x == k))
                .map_or(0, |i| i as u64 + 1);
            place = place.wrapping_add(at.wrapping_mul(width));
            width = width.wrapping_mul(1 << 16);
            k = parent;
        }
        (self.components.dast_node[k.index()], scope, place)
    }

    /// The events `fired`, by key. An event on a list's row (ADR 0041,
    /// decision 4) is one on the list too: a click on an entry is a click
    /// on the list.
    fn keyed(&self, fired: &[(CompIdx, Event)]) -> HashSet<(Key, Event)> {
        let mut out = HashSet::default();
        for &(c, e) in fired {
            out.insert((self.key(c), e));
            // An event on a reference is one on what it refers to (a
            // click on `$t` shown in a span is a click on `t`).
            for r in self.referents(c) {
                out.insert((self.key(r), e));
            }
            if let Some(list) = self.parent(c)
                && self.component_type(list).entry_row().is_some()
            {
                out.insert((self.key(list), e));
            }
        }
        out
    }

    /// Whether each pressed component's condition holds now.
    fn conditions(&self) -> HashMap<Key, bool> {
        self.pressed
            .iter()
            .filter_map(|&c| {
                let when = self.component_type(c).def().triggers?.when;
                let held = self.cells[self.comp_cells(c)[when].index()] == 1.0;
                Some((self.key(c), held))
            })
            .collect()
    }

    /// The components a tick presses, in document order: those whose
    /// condition was false `before` it and holds now (one not there before
    /// it, a new iteration's, was not false), and those waiting on an
    /// event in `fired`. One in a case not shown doesn't act (ACTIONS-1.1),
    /// and a click on or a focus of a fixed component presses nothing
    /// (INHERITANCE-1.1).
    fn follow_ups(&self, before: &HashMap<Key, bool>, fired: &HashSet<(Key, Event)>) -> Vec<Key> {
        let now = self.conditions();
        let mut out: Vec<CompIdx> = self
            .pressed
            .iter()
            .copied()
            .filter(|&c| {
                let k = self.key(c);
                now.get(&k) == Some(&true) && before.get(&k) == Some(&false)
            })
            .collect();
        if !fired.is_empty() {
            let pressed: HashSet<CompIdx> = self.pressed.iter().copied().collect();
            for (c, attr, named) in self.links_now() {
                if !pressed.contains(&c) {
                    continue;
                }
                let kind = self.component_type(c).def().attributes[attr as usize].kind;
                if let AttrKind::After(event) = kind
                    && fired.contains(&(self.key(named), event))
                    && !(matches!(event, Event::Click | Event::Focus) && self.is_fixed(named))
                    && !self.pressed_by_gesture(c, event)
                {
                    out.push(c);
                }
            }
        }
        out.retain(|&c| self.shown(c));
        out.order();
        out.dedup();
        out.into_iter().map(|c| self.key(c)).collect()
    }

    /// The requests `comp`'s action `name` makes, recording it and every
    /// action it calls in `fired`; none when its type lists no such
    /// action, or the chain of calls is too deep. Without `checked`,
    /// whether it is disabled was decided before, and isn't asked.
    fn run_action(
        &self,
        comp: CompIdx,
        name: &str,
        args: &[f64],
        depth: u32,
        checked: bool,
        (fired, math, refused): Sinks<'_>,
    ) -> Option<Vec<Request>> {
        if depth > MAX_ACTION_DEPTH || comp.index() >= self.n_components() {
            return None;
        }
        let action = self.action(comp, name)?;
        if self.refuses(comp, action) {
            return None;
        }
        // A disabled component does not act (INHERITANCE-1.4, ADR 0122):
        // what a reader does to it, and a press of a button or a submit
        // of an answer from anywhere. An input's part in its answer's
        // submit (`submit`) is the answer's act, not the input's.
        let ty = self.component_type(comp);
        // A read-only document draws everything disabled, but a reader
        // may still turn its pages (CORE-REQUESTS row 78).
        let navigation = self.read_only && ty.def().flags.navigation && name == "setPage";
        if checked
            && !navigation
            && self.comp_disabled(comp)
            && (depth == 0 || ty.is_button() || ty.takes_submissions())
        {
            return None;
        }
        // A read-only code editor takes nothing the reader enters; a button
        // or what it is bound to still changes it (codeEditor.read-only,
        // #5237).
        if depth == 0
            && ty.def().flags.read_only_attr
            && self
                .attr_through(comp, "readOnly")
                .is_some_and(|t| !t.trim().eq_ignore_ascii_case("false"))
        {
            return None;
        }
        // An answer and its extends are one, whose submissions one press
        // may be several of: each counts, and takes an attempt, after
        // those before it.
        let earlier = match action.name {
            "submitAnswer" => self.submitted_with(comp, &fired.borrow()).count() as f64,
            _ => 0.0,
        };
        let left = self.own_attempts_left(comp).map(|n| n - earlier);
        if earlier > 0.0 && left.is_some_and(|n| n < 1.0) {
            return None;
        }
        let at = fired.borrow().len();
        fired.borrow_mut().push((comp, action.event));
        let n_math = math.borrow().len();
        let view = ActionView {
            doc: self,
            comp,
            depth,
            fired,
            math,
            refused,
        };
        let n_submitters = self.submitters.borrow().len();
        let mut requests = (action.run)(&view, args);
        // Before those it submits, a check work's answers. One with no
        // attempt left submits nothing.
        if matches!(action.name, "submitAnswer" | "submitAllAnswers") && !requests.is_empty() {
            let count = ty
                .prop_index("numSubmissions")
                .map(|pi| self.comp_cells(comp)[pi]);
            let mut number = f64::NAN;
            for r in requests.iter_mut().filter(|r| Some(r.cell) == count) {
                r.value += earlier;
                number = r.value;
            }
            let left = left.map_or(f64::NAN, |n| n - 1.0);
            let mut submitters = self.submitters.borrow_mut();
            submitters.insert(n_submitters, (self.key(comp), number, left));
        }
        // An input's act that changes nothing (a value entered again, the
        // blur after an Enter), which at most ends an edit, is no act:
        // nothing waiting on it is pressed (CORE-REQUESTS row 145). A press
        // is one whatever it writes.
        if action.event == Event::Act
            && requests.iter().all(|r| r.value == NO_EDIT)
            && math.borrow().len() == n_math
            && !ty.is_button()
            && !ty.takes_submissions()
            && fired.borrow().len() == at + 1
        {
            fired.borrow_mut().truncate(at);
        }
        Some(requests)
    }

    /// Whether `comp` refuses its `action` now: what allows it is false
    /// ([`ActionDecl::only_if`]), or has no value.
    fn refuses(&self, comp: CompIdx, action: &ActionDecl) -> bool {
        action
            .only_if
            .is_some_and(|pi| self.cells[self.comp_cells(comp)[pi].index()] != 1.0)
    }

    /// A refusal at each component whose call was refused: what refuses it
    /// is a value, which may change (DIAGNOSTICS-2.2).
    fn refusals(
        &self,
        refused: RefCell<Vec<(CompIdx, &'static str)>>,
    ) -> Vec<crate::tick::Refusal> {
        refused
            .into_inner()
            .into_iter()
            .map(|(c, action)| {
                let node = self.components.dast_node[c.index()];
                crate::tick::Refusal {
                    component: Some(c),
                    node: (node != NodeId::NONE).then_some(node),
                    reason: crate::tick::RefusalReason::NotAllowedNow,
                    code: "cells-action-refused",
                    message: format!("{action} changed nothing: its target doesn't allow it now"),
                    args: crate::diagnostics::texts(vec![("action", action.to_string())]),
                }
            })
            .collect()
    }

    /// `requests` and a request for each expression and text in `math`,
    /// stored.
    fn with_math(
        &mut self,
        mut requests: Vec<Request>,
        math: RefCell<Vec<(CellIdx, Made)>>,
    ) -> Vec<Request> {
        for (cell, made) in math.into_inner() {
            let value = match made {
                Made::Math(e) => self.math.engine.store(e).to_value(),
                Made::Text(text) => self.intern(&text),
            };
            requests.push(Request { cell, value });
        }
        requests
    }
}

impl Document {
    /// Enter the edits typed and not entered (SAVING-2.4): each input
    /// whose `immediateValue` is not its `value` (a text input's, a math
    /// input's, a code editor's) runs its `updateValue`, as leaving it
    /// would. After every tick, those of the inputs that aren't shown (a
    /// case that isn't active withholds them, or `hide`) or are disabled;
    /// with `all`, every one: at
    /// a reload, after which nothing is being edited, and after a
    /// rebuild, which withholds inputs or shows them again.
    pub(crate) fn enter_edits(&mut self, out: &mut TickOutcome, all: bool) {
        let inputs = self.edit_inputs();
        if inputs.is_empty() {
            return;
        }
        self.drop_replaced_edits(&inputs, false);
        // The input typed in, while it can still be: its edit goes on,
        // also where an extend of it, which shares the edit, isn't shown
        // (#4445), and where what was typed made something (#4436).
        let typed_in = (self.editing)
            .and_then(|key| self.find_key(key))
            .filter(|&c| !self.out_of_sight(c));
        if typed_in.is_none() {
            self.editing = None;
        }
        let going_on = typed_in.and_then(|c| self.edit_cell(c));
        let pending: Vec<CompIdx> = inputs
            .into_iter()
            .filter(|&c| going_on.is_none() || self.edit_cell(c) != going_on)
            .filter(|&c| self.edit_pending(c) && (all || self.out_of_sight(c)))
            .collect();
        for c in pending {
            // The document enters it, not the reader: a disabled input
            // takes it.
            let entered = self.act_at(c, "updateValue", &[], 1, true);
            fold(out, entered);
        }
    }

    /// The cell that holds what is typed in `c` and not entered; None for a
    /// type that keeps none.
    fn edit_cell(&self, c: CompIdx) -> Option<CellIdx> {
        let at = self.component_type(c).prop_index("immediateEdit")?;
        self.comp_cells(c).get(at).copied()
    }

    /// The inputs that keep an edit not entered.
    fn edit_inputs(&self) -> Vec<CompIdx> {
        let made = self.built.edit_inputs.get_or_init(|| {
            (0..self.built.n_components())
                .map(|i| CompIdx::new(i as u32))
                .filter(|&c| {
                    let ty = self.built.component_type(c);
                    ty.prop_index("immediateBase").is_some()
                        && ty.prop_index("immediateEdit").is_some()
                })
                .collect()
        });
        made.clone()
    }

    /// Enter every edit of a state just restored (SAVING-2.4). Each saved
    /// was over its input's value, a replaced one's base being `NO_EDIT`, and that
    /// value may have an id of its own in this session: its base is the
    /// value now.
    pub(super) fn enter_restored_edits(&mut self) {
        let inputs = self.edit_inputs();
        // Nothing is being typed in a document just loaded.
        self.editing = None;
        self.drop_replaced_edits(&inputs, true);
        self.enter_edits(&mut TickOutcome::default(), true);
    }

    /// Of `inputs`, drop each edit typed over a value that is no longer the
    /// input's: a change from elsewhere replaced it, and it is gone whatever
    /// the value becomes after (INTERACTION-1.8, #4434). Its base is `NO_EDIT`,
    /// which no value is, as an entry leaves it. Nothing reads the
    /// difference now: the input shows its value since the change.
    ///
    /// A value written again as it was, a text or a math with an id of its
    /// own (ADR 0121), is no change: the edit is over it. With `restored`,
    /// each edit is.
    fn drop_replaced_edits(&mut self, inputs: &[CompIdx], restored: bool) {
        let mut kept = false;
        for &c in inputs {
            let ty = self.component_type(c);
            let base =
                (ty.prop_index("immediateBase")).and_then(|i| self.comp_cells(c).get(i).copied());
            let (Some(base), Some(value)) = (base, self.typed_over(c)) else {
                continue;
            };
            let at = |cell: CellIdx| self.cells.get(cell.index()).copied();
            // A blank is typed over as any NaN: a request keeps no NaN's
            // bits (#3695).
            let same = |a: f64, b: f64| {
                let math = crate::program::symbolic_handle;
                a == b
                    || (a.is_nan()
                        && b.is_nan()
                        && (math(a) == math(b) || math(a).is_none() || math(b).is_none()))
            };
            if let (Some(over), Some(now)) = (at(base), at(value))
                && over != NO_EDIT
                && self.is_essential(base)
                && over.to_bits() != now.to_bits()
            {
                let again = restored || same(over, now) || self.same_content(base, value);
                kept |= again;
                self.built.cells[base.index()] = if again { now } else { NO_EDIT };
            }
        }
        // Each edit kept shows again.
        if kept {
            self.recompute();
        }
    }

    /// Whether `value` holds the text, or the math as written, of `base`,
    /// an edit's base.
    fn same_content(&self, base: CellIdx, value: CellIdx) -> bool {
        use crate::program::ValueType;
        let at = |c: CellIdx| self.cells.get(c.index()).copied().filter(|v| !v.is_nan());
        let (Some(over), Some(now)) = (at(base), at(value)) else {
            return false;
        };
        match self.value_types.get(value.index()) {
            // A typed text its owner has replaced since is no text now.
            Some(ValueType::Text) => {
                let was = self.text_of(over);
                was.is_some() && was == self.text_of(now)
            }
            Some(ValueType::Math) => {
                let text = |v| self.math.engine.text(crate::sym::Handle::from_value(v));
                text(over) == text(now)
            }
            _ => false,
        }
    }

    /// Whether input `c` is out of sight, where an edit in it cannot go
    /// on (SAVING-2.4): a case around it not active, it disabled (ADR
    /// 0122), or it or a component around it hidden (`hide`, ADR 0071).
    fn out_of_sight(&self, c: CompIdx) -> bool {
        if !self.shown(c) || self.comp_disabled(c) {
            return true;
        }
        let mut at = Some(c);
        while let Some(k) = at {
            if let Some(i) = self.component_type(k).prop_index("hide")
                && let Some(&cell) = self.comp_cells(k).get(i)
                && self.cells.get(cell.index()) == Some(&1.0)
            {
                return true;
            }
            at = self.parent(k);
        }
        false
    }

    /// The cell an edit in input `c` is typed over: its `expr`, a math
    /// input's, or its `value`, where it has none or is bound to a number.
    fn typed_over(&self, c: CompIdx) -> Option<CellIdx> {
        let (ty, cells) = (self.component_type(c), self.comp_cells(c));
        let cell = |name| cells.get(ty.prop_index(name)?).copied();
        cell("expr")
            .filter(|e| self.value_types.get(e.index()) == Some(&crate::program::ValueType::Math))
            .or_else(|| cell("value"))
    }

    /// Whether input `c` has an edit not entered: its type keeps one
    /// (`immediateEdit`, `immediateBase`) and enters it (`updateValue`),
    /// the edit was typed over what it enters it into (its `expr`, a math
    /// input's, else its `value`), and differs from it. Read from those
    /// cells, which are state: `immediateValue` may not be computed (a
    /// pruned load).
    fn edit_pending(&self, c: CompIdx) -> bool {
        let ty = self.component_type(c);
        let (Some(edit), Some(base), Some(value)) = (
            ty.prop_index("immediateEdit"),
            ty.prop_index("immediateBase"),
            self.typed_over(c),
        ) else {
            return false;
        };
        if self.action(c, "updateValue").is_none() {
            return false;
        }
        let cells = self.comp_cells(c);
        let (Some(&edit), Some(&base)) = (cells.get(edit), cells.get(base)) else {
            return false;
        };
        let bits = |cell: crate::CellIdx| self.cells.get(cell.index()).map(|v| v.to_bits());
        if bits(base) != bits(value) {
            return false;
        }
        // An edit equal to the value is an entry where the input follows its
        // `prefill`: it follows it no more (INTERACTION-1.8).
        let follows = (ty.prop_index("prefill"))
            .and_then(|i| self.cells.get(cells.get(i)?.index()))
            .is_some_and(|v| !v.is_nan());
        let types = |t| self.value_types.get(value.index()) == Some(&t);
        // An expression over the number a math input is bound to: entering
        // it reads its number.
        if follows || (types(ValueType::Number) && ty.prop_index("expr").is_some()) {
            return true;
        }
        // A text by its content: a typed text has an id of its own (ADR
        // 0121).
        if types(ValueType::Text) {
            return self.text_value(edit) != self.text_value(value);
        }
        bits(edit) != bits(value)
    }
}

/// A follow-up's outcome folded into the first tick's: after a rebuild the
/// cells are numbered anew, so the outcome says it rebuilt and lists no
/// changed cell.
fn fold(out: &mut TickOutcome, tick: TickOutcome) {
    out.dropped.extend(tick.dropped);
    out.refusals.extend(tick.refusals);
    out.rebuild_passes += tick.rebuild_passes;
    if tick.rebuild_error.is_some() {
        out.rebuild_error = tick.rebuild_error;
        out.failure = tick.failure;
    }
    if out.rebuilt || tick.rebuilt {
        out.rebuilt = true;
        out.changed.clear();
        return;
    }
    let seen: HashSet<_> = out.changed.iter().copied().collect();
    out.changed
        .extend(tick.changed.into_iter().filter(|c| !seen.contains(c)));
}

/// Click targets (ADR 0092): what a renderer shows as clickable.
impl Document {
    /// Whether `comp`'s `fixed` is set now (ADR 0087): a click on it or a
    /// focus of it presses nothing (INHERITANCE-1.1).
    fn is_fixed(&self, comp: CompIdx) -> bool {
        self.fixed_cell(comp)
            .is_some_and(|cell| self.cells[cell.index()] == 1.0)
    }

    /// The cell that says whether `comp` is fixed, if its type has one.
    fn fixed_cell(&self, comp: CompIdx) -> Option<CellIdx> {
        let pi = self.component_type(comp).hold_prop(0)?;
        self.comp_cells(comp).get(pi).copied()
    }

    /// Whether a click on `comp` presses something: a component the
    /// document presses (ADR 0042) waits on a click of it, through an
    /// attribute it does not ignore (`triggerWhenObjectsClicked`, unless it
    /// has a `triggerWhen` or sits in a `<triggerSet>`), as the current
    /// core's `clickTarget` says; a fixed component is no click target
    /// (INHERITANCE-1.1), nor one only an action in content not shown
    /// names (ACTIONS-1.1, #5809).
    pub fn click_target(&self, comp: CompIdx) -> bool {
        self.click_target_reading(comp, &mut Vec::new())
    }

    /// [`Self::click_target`], with the cells the answer was read from put
    /// in `reads`: when one changes, the answer may.
    pub(crate) fn click_target_reading(&self, comp: CompIdx, reads: &mut Vec<CellIdx>) -> bool {
        reads.extend(self.fixed_cell(comp));
        if self.is_fixed(comp) {
            return false;
        }
        let chosen = &self.components.chosen;
        let mut names: Vec<CompIdx> = vec![comp];
        names.extend(self.referents(comp));
        for named in names.iter().filter_map(|c| chosen.get(c)) {
            reads.extend(named.index.iter().map(|&(cell, _)| cell));
        }
        let pressed: HashSet<CompIdx> = self.pressed.iter().copied().collect();
        let waits = |c: CompIdx, attr: u16| {
            pressed.contains(&c)
                && matches!(
                    self.component_type(c).def().attributes[attr as usize].kind,
                    AttrKind::After(Event::Click)
                )
        };
        for (c, attr, chosen) in &self.components.chosen_links {
            if waits(*c, *attr) && chosen.of.iter().flatten().any(|of| names.contains(of)) {
                reads.extend(chosen.index.iter().map(|&(cell, _)| cell));
            }
        }
        let mut is_one = false;
        for (c, attr, named) in self.links_now() {
            if names.contains(&named) && waits(c, attr) {
                reads.extend(self.gates_around(c));
                is_one |= self.shown(c);
            }
        }
        is_one
    }

    /// Each link: those written to one component, and those through a list
    /// entry an index from cells names, to the one it names now (#5801).
    fn links_now(&self) -> impl Iterator<Item = (CompIdx, u16, CompIdx)> + '_ {
        (self.components.links.iter().copied())
            .chain(
                (self.components.chosen_links.iter())
                    .filter_map(|(c, attr, chosen)| Some((*c, *attr, self.chosen_now(chosen)?))),
            )
            .chain(self.chained_in_extends().iter().copied())
    }

    /// The links of what an extend of a container made: an action its
    /// original chains to something in the container is chained to the
    /// extend's own (ACTIONS-1.1, #6027). One chained to something outside
    /// runs in the original alone.
    fn chained_in_extends(&self) -> &[(CompIdx, u16, CompIdx)] {
        self.built.chained.get_or_init(|| {
            if self.loaded.made_from.is_empty() {
                return Vec::new();
            }
            let waits = |c: CompIdx| {
                let attributes = &self.component_type(c).def().attributes;
                let links = &self.components.links;
                links[links.partition_point(|&(k, _, _)| k < c)..]
                    .iter()
                    .take_while(move |&&(k, _, _)| k == c)
                    .filter(|&&(_, attr, _)| {
                        matches!(attributes[usize::from(attr)].kind, AttrKind::After(_))
                    })
                    .map(|&(_, attr, named)| (attr, named))
            };
            let mut inside: HashMap<CompIdx, Vec<CompIdx>> = HashMap::default();
            let mut out = Vec::new();
            for &c in &self.pressed {
                if waits(c).next().is_some() || !self.made_by_a_copy(c) {
                    continue;
                }
                let Some(of) = self.chain_of(c).find(|&r| waits(r).next().is_some()) else {
                    continue;
                };
                if inside.is_empty() {
                    for k in CompIdx::below(self.n_components()) {
                        if let Some(p) = self.parent(k) {
                            inside.entry(p).or_default().push(k);
                        }
                    }
                }
                out.extend(waits(of).filter_map(|(attr, named)| {
                    Some((c, attr, self.counterpart(c, named, &inside)?))
                }));
            }
            out
        })
    }

    /// What `c` was made from, and what that was made from in turn.
    fn chain_of(&self, c: CompIdx) -> impl Iterator<Item = CompIdx> + '_ {
        std::iter::successors(self.components.referent(c), |&r| {
            self.components.referent(r)
        })
        .take(64)
    }

    /// What `named`, in the original of an extended container `c` is in,
    /// is in that extend, with what each component holds in `inside`.
    fn counterpart(
        &self,
        c: CompIdx,
        named: CompIdx,
        inside: &HashMap<CompIdx, Vec<CompIdx>>,
    ) -> Option<CompIdx> {
        let around = |c: CompIdx| std::iter::successors(self.parent(c), |&p| self.parent(p));
        for extend in around(c) {
            for original in self.chain_of(extend) {
                let Some(depth) = around(named).position(|p| p == original) else {
                    continue;
                };
                let mut path: Vec<CompIdx> = around(named).take(depth).collect();
                path.reverse();
                path.push(named);
                return path.iter().try_fold(extend, |at, part| {
                    (inside.get(&at)?.iter().copied())
                        .find(|&k| self.chain_of(k).any(|r| r == *part))
                });
            }
            if self.components.dast_node[extend.index()] != NodeId::NONE {
                break;
            }
        }
        None
    }
}

impl Document {
    /// What `c` refers to, and what that refers to in turn, while each is
    /// a reference written as a macro (`$t`), which a click on stands for
    /// a click on what it shows. An element of its own, an extend
    /// (`<point extend="$P"/>`), is a component a click on is its own
    /// (REFERENCES-2.3), and the chain stops there. So is one that an
    /// extend or a copy of a container made (`$h.t` of `<graph name="h"
    /// extend="$g"/>`, ACTIONS-1.1, COPIES-1.1).
    fn referents(&self, c: CompIdx) -> impl Iterator<Item = CompIdx> + '_ {
        let mut at = Some(c);
        std::iter::from_fn(move || {
            let cur = at.take()?;
            if self.written_tag(cur).is_some_and(|t| !t.is_empty()) {
                return None;
            }
            let next = self.referent(cur)?;
            if self.made_by_a_copy(cur) {
                return None;
            }
            at = Some(next);
            Some(next)
        })
        .take(64)
    }

    /// Whether `c`, made for no element of its own, was made for an extend
    /// or a copy of a container: the nearest around it that an element made
    /// is one, and `c` is not in what a reference written there shows.
    fn made_by_a_copy(&self, c: CompIdx) -> bool {
        let made_from = &self.loaded.made_from;
        if made_from.is_empty() {
            return false;
        }
        let node = |c: CompIdx| self.components.dast_node[c.index()];
        let none = crate::dast::NodeId::NONE;
        let mut written = none;
        for at in std::iter::successors(Some(c), |&c| self.parent(c)) {
            let n = node(at);
            if n != none {
                let is = |k| made_from.binary_search(&(n, k)).is_ok();
                return is(none) && (written == none || !is(written));
            }
            if let Some(&r) = self.components.ref_node.get(&at) {
                written = r;
            }
        }
        false
    }
}

impl Built {
    /// The components something other than a student presses (ADR 0042),
    /// in document order: those of a type with `triggers`, but not one
    /// inside another such (a `<triggerSet>`'s buttons), which only it
    /// presses.
    pub(super) fn pressed_components(&self) -> Vec<CompIdx> {
        let presses = |c: CompIdx| self.component_type(c).def().triggers.is_some();
        CompIdx::below(self.n_components())
            .filter(|&c| presses(c) && !self.parent(c).is_some_and(presses))
            .collect()
    }
}
