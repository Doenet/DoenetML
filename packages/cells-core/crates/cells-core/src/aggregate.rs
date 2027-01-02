//! The aggregate walks a build and the template graph share (#3048): the
//! document's and each section's credit, a gated type's `completed`, `justSubmitted`, check work credit, and the
//! sections' and equations' numbers. A build materializes them from the
//! tree it stamped (`build/expand/aggregate.rs`); the template graph makes
//! them over its templates, one iteration standing for every iteration
//! (`compile/graph/aggregate.rs`), and must make them as a build does, so
//! the walks are written once, here, over [`AggregateTree`].
//!
//! Every case of a reactive choice is built, so each inactive case
//! contributes through a *gate*, the product of the `active` cells of the
//! cases around it. `hide` gates nothing.
//!
//! **Credit**: the document and each section that aggregates scores hold
//! the weighted mean of their scored items' credit (answers and
//! aggregating sections, looking through sections that do not aggregate),
//! each weight multiplied by its gate. With no weight the credit is 1.
//!
//! **Steps** (ADR 0062): a type with a [`StepGate`] (a `<cascade>`) gates
//! each of its steps, found through the structure, by its place: the
//! k-th (from 0) is there while k is at most the type's `completed`, how
//! many leading steps' progress credit is 1, or its `all` is 1. That says
//! what is shown (`document/cascade.rs`) and no more: every credit, and
//! the numbers, count every step (ANSWERS-1.5).
//!
//! **Numbers**: a section's `number` is 1 plus the gates of the sections
//! before it among its siblings, counted through the containers expanded
//! in place, whatever its type says is structure ([`StructureKind`]:
//! choices, cases, groups, repeats, collects), and through the containers
//! the divisions' sequence passes through (a `<div>`). A list item (a
//! `<part>`, a `<problems>`'s problem) is numbered among its parent's
//! sectioning children instead, through the structure only (ADR 0054).
//!
//! **Equations** (ADR 0044, amended): a numbered equation's `number` (a
//! `<men>`'s, a numbered `<mrow>`'s) is 1 plus the gates of the numbered
//! equations before it in the whole document, through every container,
//! repeat and choice, but those a `<setup>` holds, which are numbered apart
//! (PROPERTIES-2.4). One that is not numbered takes no number (NaN).
//!
//! A collection that crosses a repeat makes the aggregate a *counted
//! value* (ADR 0028).

use std::hash::Hash;

use crate::compile::ir::{Flow, Source};
use crate::components::Role;
use crate::components::{
    AggOp, Aggregate, Collection, ComponentType, Numbered, Numbering, Scored, StepGate,
    StructureKind, TablePart,
};
use crate::limits::SCORE_CHUNK as CHUNK;
use crate::limits::byte;
use crate::program::{OpSpec, VecOp};

/// What an aggregate's node is defined as, which each side turns into its
/// own source: a build's `BuiltSource`, the graph's `Def`.
pub(crate) enum Fill<N> {
    /// The value of another node.
    Alias(N),
    /// An operator over nodes.
    Op(OpSpec, Vec<N>),
    /// A constant.
    Const(f64),
    /// A constant the walk counted: a counted value (ADR 0028) where the
    /// node's port is one, which follows the counts.
    Counted(f64),
}

/// A step of a gated type, with the product of the cases between it and
/// that type (ADR 0062).
pub(crate) type GatedStep<C, N> = (C, Option<N>);

/// A gated type and its steps, as [`AggregateTree::stepped`] finds them.
pub(crate) type Stepped<C, N> = (C, Vec<GatedStep<C, N>>);

/// A scored item for check work: its gate, its gated weight and its check
/// work's credit.
type CheckWorkItem<N> = (Option<N>, N, N);

/// One scored item, as a scoring walk finds it: its weight, gated by the
/// cases around it, its credit, and its progress credit (ADR
/// 0062).
#[derive(Clone, Copy)]
pub(crate) struct ScoredItem<N> {
    pub(crate) weight: N,
    pub(crate) credit: N,
    pub(crate) progress: N,
}

/// What the equations' walk counts, each with the flag that says whether
/// one is numbered, and whether one whose flag is given by a reference is
/// counted behind it: the equations (ADR 0044, amended), the figures
/// and tables, which share a count (#3001), and the footnotes, which have
/// no flag and are each counted.
const COUNTED: [(Collection, &str, bool); 3] = [
    (Collection::Equations, "numbered", true),
    (Collection::Figures, "numbered", true),
    (Collection::Footnotes, "numbered", false),
];

/// Sections counted so far among one component's flattened children: a
/// constant count of those outside any case, plus a node summing the gates
/// of the rest.
pub(crate) struct Counter<N> {
    pub(crate) known: f64,
    pub(crate) before: Option<N>,
    /// A section was counted in a repeat (or a collect from one) before
    /// the next one, so its number follows the counts.
    pub(crate) follows: bool,
    /// The number nodes counted so far.
    pub(crate) numbered: Vec<N>,
    /// The sections counted from here on are numbered as the template
    /// graph's one iteration stands for every iteration, or as every
    /// option of a select is built, where a build numbers them by its
    /// iteration or its picks: a scope constant whose value the graph does
    /// not hold (ADR 0037). A build, which numbers what it stamped, does
    /// not read it.
    pub(crate) varies: bool,
    /// The count nodes of the repeats and load-time choices counted from
    /// before here, each a count the numbers from here on depend on: one
    /// that reads such a number is a loop (DIAGNOSTICS-2.5, #4346).
    pub(crate) counts: Vec<N>,
}

impl<N> Default for Counter<N> {
    fn default() -> Self {
        Counter {
            known: 0.0,
            before: None,
            follows: false,
            numbered: Vec::new(),
            varies: false,
            counts: Vec::new(),
        }
    }
}

/// Where a [`Counter`] stood before a repeat.
#[derive(Clone, Copy)]
pub(crate) struct Mark<N> {
    known: f64,
    before: Option<N>,
    follows: bool,
    start: usize,
}

impl<N: Copy> Mark<N> {
    fn of(c: &Counter<N>) -> Mark<N> {
        Mark {
            known: c.known,
            before: c.before,
            follows: c.follows,
            start: c.numbered.len(),
        }
    }
}

/// The list items counted so far among one component's children, and the
/// product of the cases between it and the child being counted: a
/// container the divisions pass through bounds the list items, so the two
/// sequences can sit behind different cases.
pub(crate) struct Items<N> {
    counter: Counter<N>,
    gate: Option<N>,
}

impl<N> Default for Items<N> {
    fn default() -> Self {
        Items {
            counter: Counter::default(),
            gate: None,
        }
    }
}

/// The two sequences one component numbers its children in (ADR 0054):
/// the divisions', and its list items' when it has any.
pub(crate) struct Seq<N> {
    div: Counter<N>,
    /// The titled blocks' counter, beside the divisions' (PROPERTIES-2.2).
    blocks: Counter<N>,
    items: Option<Items<N>>,
    /// Its sectioning children are its list's items.
    as_list: bool,
}

/// The tree an aggregate walks, and the nodes it makes: a build's stamped
/// components and slots, or the template graph's components and nodes.
/// The required methods are what differs between the two; the provided
/// ones are the walks.
/// Whether a container aggregates the scores of what it holds: decided by
/// the document, or while node `N`, a 0/1, is 1 (#3010).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Aggregates<N> {
    Never,
    Always,
    While(N),
}

impl<N> Aggregates<N> {
    /// Whether it may aggregate.
    pub(crate) fn ever(&self) -> bool {
        !matches!(self, Aggregates::Never)
    }
}

pub(crate) trait AggregateTree {
    /// A component of the tree.
    type C: Copy + Eq + Hash;
    /// A node: a slot, or a graph node.
    type N: Copy + Eq;

    // ---- the tree ----------------------------------------------------

    /// The component children of `c`, in document order.
    fn children_of(&self, c: Self::C) -> Vec<Self::C>;
    /// The type of `c`.
    fn type_of(&self, c: Self::C) -> ComponentType;
    /// Whether `c`, written `<answer>`, is lost for what the author wrote
    /// ([`Plans::unscored`](crate::compile::ir::Plans)), and so no scored
    /// item; None where it is made for no `<answer>`. Any other that could
    /// not be built is an item of weight 1 that earns nothing, so a document
    /// it is in never has full credit for want of it.
    fn written_answer(&self, c: Self::C) -> Option<bool>;
    /// Where the document's own counters of divisions start
    /// ([`Plans::counters_start`](crate::compile::ir::Plans)).
    fn counters_start(&self) -> crate::components::containers::CountersStart;
    /// Whether `c` is passed over by the walks for scored items: a repeat's
    /// item, never drawn, is no component of the current core's, and what
    /// `$v` shows of it is scored, not it (#4346); an answer the author's
    /// error lost is no item (#4818), nor is any other refused element.
    fn is_unscored(&self, c: Self::C) -> bool {
        self.is_iteration_item(c)
            || match self.written_answer(c) {
                Some(lost) => lost,
                None => self.type_of(c).plays(Role::Refused),
            }
    }
    /// Every component an aggregate may sit on.
    fn all_components(&self) -> Vec<Self::C>;
    /// Whether any component's type is one `pred` takes, without listing
    /// them.
    fn any_component(&self, pred: &dyn Fn(ComponentType) -> bool) -> bool {
        self.all_components()
            .into_iter()
            .any(|c| pred(self.type_of(c)))
    }
    /// The props of `c`'s own plan; None for a copy, which has none.
    fn plan_props(&self, c: Self::C) -> Option<&[Source]>;
    /// Whether `c` is an element's own component, not a copy.
    fn is_own(&self, c: Self::C) -> bool;
    /// Whether prop `prop` of `c` is the constant 0/1 flag, on. A copy's
    /// is an alias, so it is not.
    fn flag_on(&self, c: Self::C, prop: usize) -> bool;
    /// The constant prop `prop` of `c`, when it is one.
    fn const_of(&self, c: Self::C, prop: usize) -> Option<f64>;
    /// Whether collect `c` follows the counts of the repeats it gathers
    /// from.
    fn follows_counts_of(&self, c: Self::C) -> bool;
    /// Whether `c` is a load-time choice (a `<select>`) whose picks the
    /// walk does not see one by one: the template graph's.
    fn picks_at_load(&self, c: Self::C) -> bool;
    /// Whether what `c`, a load-time choice, picks can differ: not one of
    /// a single option that picks it.
    fn picks_vary(&self, c: Self::C) -> bool {
        self.picks_at_load(c)
    }
    /// Whether `c` is the item of a repeat over content, which is no
    /// component of the current core's: it takes no number.
    /// The ports of sort or shuffle `o`'s `componentOrder`, one a place
    /// shown: the 1-based place written of the child shown there.
    fn shown_order(&self, o: Self::C) -> Option<Vec<Self::N>> {
        let ty = self.type_of(o);
        let shape = ty.shape();
        let i = shape.sequence_position("componentOrder")?;
        let n = self.children_of(o).len();
        let n_public = ty.prop_defs().len() + shape.list_props(n);
        let slots = shape.sequence_slots(n_public, i);
        (slots.len() == n).then(|| slots.map(|p| self.port(o, p)).collect())
    }
    fn is_iteration_item(&self, _c: Self::C) -> bool {
        false
    }
    /// The nodes of what decides how many things structure `c` makes: a
    /// repeat's count, a load-time choice's `numToSelect`, the counts a
    /// collect follows; none where the walk does not look for loops through
    /// the numbers (a build's).
    fn count_nodes(&self, _c: Self::C) -> Vec<Self::N> {
        Vec::new()
    }

    // ---- the nodes ---------------------------------------------------

    /// The node of prop `prop` of `c`.
    fn port(&self, c: Self::C, prop: usize) -> Self::N;
    /// The one node holding the constant `v`.
    fn constant_node(&mut self, v: f64) -> Self::N;
    /// A node holding operator `spec` over `inputs`, made where `at` is.
    fn op_at(&mut self, at: Self::C, spec: OpSpec, inputs: Vec<Self::N>) -> Self::N;
    /// A node holding output `k` of vector node `of`, made where `at` is.
    fn vec_out_at(&mut self, at: Self::C, of: Self::N, k: u8) -> Self::N;
    /// Define `s`, a node its plan aggregates by `op`, as `fill`.
    fn fill(&mut self, s: Self::N, op: AggOp, fill: Fill<Self::N>);
    /// Define `s`, a section's or an equation's `number`, as the next
    /// number `counter` gives.
    fn set_number(&mut self, s: Self::N, counter: &Counter<Self::N>);
    /// The node of the count `known`, made where `at` is; `varies` when a repeat or a load-time
    /// choice is passed before it.
    fn place(&mut self, at: Self::C, known: f64, varies: bool) -> Self::N;

    // ---- counted values ----------------------------------------------

    /// Whether node `n` sits in more repeats than component `c`: an
    /// aggregate of `c` that reads it is a counted value. A build counts
    /// what it stamped instead ([`Fill::Counted`]).
    fn deeper(&self, c: Self::C, n: Self::N) -> bool;
    /// Whether component `k` sits in more repeats than `c`.
    fn deeper_comp(&self, c: Self::C, k: Self::C) -> bool;
    /// Record `s` as a counted value.
    fn mark_counted(&mut self, s: Self::N);

    // ---- the walks ---------------------------------------------------

    /// `x`, times `gate` when there is one, made where `at` is.
    fn gate_by(&mut self, gate: Option<Self::N>, x: Self::N, at: Self::C) -> Self::N {
        match gate {
            None => x,
            Some(g) => self.op_at(at, OpSpec::Mul, vec![g, x]),
        }
    }

    /// `gate`, times `k`'s `active` when `k` is a gate
    /// ([`StructureKind::Gate`]), made where `k` is.
    fn gate_through(&mut self, gate: Option<Self::N>, k: Self::C) -> Option<Self::N> {
        let Some(active) = self.type_of(k).gate_prop() else {
            return gate;
        };
        let active = self.port(k, active);
        Some(self.gate_by(gate, active, k))
    }

    /// Whether `section` aggregates the credit of what it holds, by its flag
    /// ([`Scored::Aggregates`]).
    fn aggregates_scores(&self, section: Self::C) -> Aggregates<Self::N> {
        let Some(Scored::Aggregates { when, .. }) = self.type_of(section).scored() else {
            return Aggregates::Never;
        };
        match self.const_of(section, when) {
            Some(on) if on != 0.0 => Aggregates::Always,
            Some(_) => Aggregates::Never,
            None => Aggregates::While(self.port(section, when)),
        }
    }

    /// `gate`, times 1 while `aggregates` is off: the gate of what a
    /// section that aggregates while a value is on holds, counted on its
    /// own while it is off. None for one that always aggregates.
    fn gate_off(
        &mut self,
        gate: Option<Self::N>,
        aggregates: Aggregates<Self::N>,
        k: Self::C,
    ) -> Option<Self::N> {
        let Aggregates::While(on) = aggregates else {
            return None;
        };
        let off = self.op_at(k, OpSpec::Not, vec![on]);
        Some(self.gate_by(gate, off, k))
    }

    /// The nodes of `c`'s credit and its percentage: the props its type
    /// declares as those aggregates over its scored items.
    fn credit_slots(&self, c: Self::C) -> (Self::N, Self::N) {
        let ty = self.type_of(c);
        let at = |op| {
            ty.aggregate_prop(op, Collection::ScoredItems)
                .expect("credit aggregated over scored items")
        };
        (
            self.port(c, at(AggOp::Credit)),
            self.port(c, at(AggOp::PercentCredit)),
        )
    }

    /// The node of `c`'s progress credit, when its type declares one.
    fn progress_slot(&self, c: Self::C) -> Option<Self::N> {
        self.type_of(c)
            .aggregate_prop(AggOp::ProgressCredit, Collection::ScoredItems)
            .map(|p| self.port(c, p))
    }

    /// `creditAchieved` of the document or an aggregating section `c`: the
    /// weighted mean of its scored items, and its percentage that times
    /// 100; with nothing to score, full credit. Its progress credit too,
    /// when its type declares one (a `<cascade>` declares only that).
    fn credit(&mut self, c: Self::C) {
        let mut items = Vec::new();
        self.scored_items(c, None, &mut items);
        let deeper = items.iter().any(|i| self.deeper(c, i.credit));
        let ty = self.type_of(c);
        let credit = ty.aggregate_prop(AggOp::Credit, Collection::ScoredItems);
        if credit.is_some() {
            let (s, p) = self.credit_slots(c);
            if deeper {
                self.mark_counted(s);
                self.mark_counted(p);
            }
            let pairs: Vec<_> = items.iter().map(|i| (i.weight, i.credit)).collect();
            self.carried_weight(c, &pairs, deeper);
            match self.mean_credit(c, pairs) {
                Some(mean) => {
                    self.fill(s, AggOp::Credit, Fill::Alias(mean));
                    let hundred = self.constant_node(100.0);
                    self.fill(
                        p,
                        AggOp::PercentCredit,
                        Fill::Op(OpSpec::Mul, vec![s, hundred]),
                    );
                }
                None => {
                    self.fill(s, AggOp::Credit, Fill::Counted(1.0));
                    self.fill(p, AggOp::PercentCredit, Fill::Counted(100.0));
                }
            }
        }
        let Some(s) = self.progress_slot(c) else {
            return;
        };
        // Nothing to score: no progress, its heading not started (row 2
        // of the viewer's requests, as the current core draws it), though
        // its credit is full. A count of a repeat decides which, so it
        // follows the counts, as the credit does.
        if deeper {
            self.mark_counted(s);
        }
        if items.is_empty() {
            self.fill(s, AggOp::ProgressCredit, Fill::Counted(0.0));
            return;
        }
        // The same as its credit while no item's progress differs from its
        // credit.
        if let Some(ci) = credit
            && items.iter().all(|i| i.progress == i.credit)
        {
            let credit = self.port(c, ci);
            self.fill(s, AggOp::ProgressCredit, Fill::Alias(credit));
            return;
        }
        if deeper {
            self.mark_counted(s);
        }
        let pairs = items.iter().map(|i| (i.weight, i.progress)).collect();
        let progress = match self.mean_credit(c, pairs) {
            Some(mean) => Fill::Alias(mean),
            None => Fill::Counted(1.0),
        };
        self.fill(s, AggOp::ProgressCredit, progress);
    }

    /// A section that does not aggregate its scores: its credit the
    /// weighted mean of what it holds, as an aggregating section's, which
    /// its parent doesn't count as an item (ANSWERS-1.5: a section's
    /// `creditAchieved` whether or not it aggregates); and its progress the
    /// mean progress of what it holds, which a `<cascade>` reads of it as a
    /// step (amended by #2808: a cascade tracks its steps' progress and
    /// does not make them aggregate).
    fn untracked_credit(&mut self, c: Self::C) {
        // It carries no weight (ANSWERS-1.5).
        if let Some(w) = self
            .type_of(c)
            .aggregate_prop(AggOp::CarriedWeight, Collection::ScoredItems)
        {
            let s = self.port(c, w);
            self.fill(s, AggOp::CarriedWeight, Fill::Const(0.0));
        }
        let (s, p) = self.credit_slots(c);
        let mut items = Vec::new();
        self.scored_items(c, None, &mut items);
        let deeper = items.iter().any(|i| self.deeper(c, i.credit));
        if deeper {
            self.mark_counted(s);
            self.mark_counted(p);
        }
        let pairs = items.iter().map(|i| (i.weight, i.credit)).collect();
        match self.mean_credit(c, pairs) {
            Some(mean) => {
                self.fill(s, AggOp::Credit, Fill::Alias(mean));
                let hundred = self.constant_node(100.0);
                self.fill(
                    p,
                    AggOp::PercentCredit,
                    Fill::Op(OpSpec::Mul, vec![s, hundred]),
                );
            }
            None => {
                self.fill(s, AggOp::Credit, Fill::Counted(1.0));
                self.fill(p, AggOp::PercentCredit, Fill::Counted(100.0));
            }
        }
        let Some(ps) = self.progress_slot(c) else {
            return;
        };
        // Nothing to score: no progress, as above.
        if deeper {
            self.mark_counted(ps);
        }
        if items.is_empty() {
            self.fill(ps, AggOp::ProgressCredit, Fill::Counted(0.0));
            return;
        }
        // The same as its credit while no item's progress differs from its
        // credit.
        if items.iter().all(|i| i.progress == i.credit) {
            self.fill(ps, AggOp::ProgressCredit, Fill::Alias(s));
            return;
        }
        if items.iter().any(|i| self.deeper(c, i.progress)) {
            self.mark_counted(ps);
        }
        let pairs = items.iter().map(|i| (i.weight, i.progress)).collect();
        let progress = match self.mean_credit(c, pairs) {
            Some(mean) => Fill::Alias(mean),
            None => Fill::Counted(1.0),
        };
        self.fill(ps, AggOp::ProgressCredit, progress);
    }

    /// The weight aggregating container `c` carries, when its type
    /// declares one (ANSWERS-1.5, #3703): its written weight while its
    /// scored items, (weight, credit) in `pairs`, weigh anything, else 0.
    fn carried_weight(&mut self, c: Self::C, pairs: &[(Self::N, Self::N)], deeper: bool) {
        let ty = self.type_of(c);
        let Some(w) = ty.aggregate_prop(AggOp::CarriedWeight, Collection::ScoredItems) else {
            return;
        };
        let written = ty
            .prop_index("weightWritten")
            .expect("a carried weight beside the weight written");
        let (s, written) = (self.port(c, w), self.port(c, written));
        if deeper {
            self.mark_counted(s);
        }
        // The items' total weight, a sum of their weights alone, which
        // folds to a constant where they are constants.
        let mut weights: Vec<Self::N> = pairs.iter().map(|&(w, _)| w).collect();
        while weights.len() > 1 {
            weights = weights
                .chunks(CHUNK)
                .map(|chunk| match chunk {
                    [one] => *one,
                    _ => self.op_at(
                        c,
                        OpSpec::Vec(VecOp::Reduce {
                            op: crate::program::Reduction::Sum,
                            n: byte(chunk.len()),
                        }),
                        chunk.to_vec(),
                    ),
                })
                .collect();
        }
        let fill = match weights.first() {
            None => Fill::Counted(0.0),
            Some(&total) => {
                let zero = self.constant_node(0.0);
                let weighs = self.op_at(c, OpSpec::Lt, vec![zero, total]);
                Fill::Op(OpSpec::Mul, vec![written, weighs])
            }
        };
        self.fill(s, AggOp::CarriedWeight, fill);
    }

    /// The weighted mean of `items`, the scored items inside `c`; None
    /// when there are none.
    fn mean_credit(&mut self, c: Self::C, items: Vec<(Self::N, Self::N)>) -> Option<Self::N> {
        self.weighted_mean(c, items).map(|(mean, _)| mean)
    }

    /// The weighted mean of `items` inside `c`, (weight, credit) each, and
    /// their total weight; None when there are none. Chunks of at most
    /// `CHUNK`; each level's means and totals are the next level's credits
    /// and weights.
    fn weighted_mean(
        &mut self,
        c: Self::C,
        mut items: Vec<(Self::N, Self::N)>,
    ) -> Option<(Self::N, Self::N)> {
        if items.is_empty() {
            return None;
        }
        loop {
            let mut next = Vec::with_capacity(items.len().div_ceil(CHUNK));
            for chunk in items.chunks(CHUNK) {
                let inputs: Vec<Self::N> = chunk
                    .iter()
                    .map(|&(w, _)| w)
                    .chain(chunk.iter().map(|&(_, c)| c))
                    .collect();
                let n = byte(chunk.len());
                let mean = self.op_at(c, OpSpec::Vec(VecOp::WeightedMean { n }), inputs);
                let total = self.vec_out_at(c, mean, 1);
                next.push((total, mean));
            }
            if let [(total, mean)] = next.as_slice() {
                return Some((*mean, *total));
            }
            items = next;
        }
    }

    /// Each scored item under `c`, in document order, its weight gated:
    /// answers, and sections that aggregate; other sections and containers
    /// are looked through, `<setup>` is not. A step a `<cascade>` holds
    /// back is scored as any other (ANSWERS-1.5).
    fn scored_items(
        &mut self,
        c: Self::C,
        gate: Option<Self::N>,
        out: &mut Vec<ScoredItem<Self::N>>,
    ) {
        for k in self.children_of(c) {
            let aggregates = self.aggregates_scores(k);
            if self.is_unscored(k) {
                continue;
            }
            if self.type_of(k).plays(Role::Refused) {
                let one = self.constant_node(1.0);
                let zero = self.constant_node(0.0);
                let weight = self.gate_by(gate, one, k);
                out.push(ScoredItem {
                    weight,
                    credit: zero,
                    progress: zero,
                });
                continue;
            }
            let (weight, credit, progress) = match self.type_of(k).scored() {
                Some(Scored::Skip) => continue,
                Some(Scored::Item {
                    credit,
                    weight,
                    hand_graded,
                    responded,
                    ..
                }) => {
                    let credit = self.item_credit(k, credit);
                    let progress = self
                        .item_progress(k, hand_graded, responded)
                        .unwrap_or(credit);
                    (self.port(k, weight), credit, progress)
                }
                // Its weight is 0 while it doesn't aggregate.
                Some(Scored::Aggregates { weight, .. }) if aggregates.ever() => {
                    let credit = self.credit_slots(k).0;
                    let progress = self.progress_slot(k).unwrap_or(credit);
                    (self.port(k, weight), credit, progress)
                }
                _ => {
                    let g = self.gate_through(gate, k);
                    self.scored_items(k, g, out);
                    continue;
                }
            };
            let weight = self.gate_by(gate, weight, k);
            out.push(ScoredItem {
                weight,
                credit,
                progress,
            });
            if let Some(g) = self.gate_off(gate, aggregates, k) {
                self.scored_items(k, Some(g), out);
            }
        }
    }

    /// A scored item's credit: its `credit` prop, no credit while NaN (a
    /// blank response checks as NaN).
    fn item_credit(&mut self, k: Self::C, credit: usize) -> Self::N {
        let checked = self.port(k, credit);
        let zero = self.constant_node(0.0);
        self.op_at(k, OpSpec::NanTo, vec![checked, zero])
    }

    /// The progress of item `k` where it is not its credit: a
    /// hand-graded answer's (its literal `hand_graded` flag on) is
    /// `responded`, 1 once answered (ADR 0098); None for any other.
    fn item_progress(
        &mut self,
        k: Self::C,
        hand_graded: usize,
        responded: usize,
    ) -> Option<Self::N> {
        if !self.flag_on(k, hand_graded) {
            return None;
        }
        Some(self.item_credit(k, responded))
    }

    /// `justSubmitted` of `c`, when its type declares it (ADR 0097): 1
    /// while each scored item under it in an active case was just
    /// submitted, through a weighted mean of the items' 0/1 weighted by
    /// their gates being 1; 1 with no item.
    fn just_submitted(&mut self, c: Self::C) {
        let ty = self.type_of(c);
        let Some(at) = ty.aggregate_prop(AggOp::JustSubmitted, Collection::ScoredItems) else {
            return;
        };
        let s = self.port(c, at);
        let mut items = Vec::new();
        self.submitted_items(c, None, &mut items);
        if items.iter().any(|&(_, j)| self.deeper(c, j)) {
            self.mark_counted(s);
        }
        let fill = match items.as_slice() {
            [] => Fill::Counted(1.0),
            &[(None, just)] => Fill::Alias(just),
            _ => {
                let one = self.constant_node(1.0);
                let pairs = items.iter().map(|&(g, j)| (g.unwrap_or(one), j)).collect();
                let mean = self.mean_credit(c, pairs).expect("an item");
                Fill::Op(OpSpec::Eq, vec![mean, one])
            }
        };
        self.fill(s, AggOp::JustSubmitted, fill);
    }

    /// Each scored item under `c`, as [`Self::scored_items`] finds them,
    /// as its gate (the cases around it) and its
    /// `justSubmitted`. An aggregating item that declares none is left
    /// out.
    fn submitted_items(
        &mut self,
        c: Self::C,
        gate: Option<Self::N>,
        out: &mut Vec<(Option<Self::N>, Self::N)>,
    ) {
        for k in self.children_of(c) {
            // A repeat's item, never drawn: not it (#4346).
            if self.is_iteration_item(k) {
                continue;
            }
            let ty = self.type_of(k);
            let aggregates = self.aggregates_scores(k);
            let just = match ty.scored() {
                Some(Scored::Skip) => continue,
                Some(Scored::Item { just_submitted, .. }) => Some(self.port(k, just_submitted)),
                Some(Scored::Aggregates { .. }) if aggregates.ever() => ty
                    .aggregate_prop(AggOp::JustSubmitted, Collection::ScoredItems)
                    .map(|p| self.port(k, p)),
                _ => {
                    let g = self.gate_through(gate, k);
                    self.submitted_items(k, g, out);
                    continue;
                }
            };
            if let Some(just) = just {
                let gate = match aggregates {
                    Aggregates::While(on) => Some(self.gate_by(gate, on, k)),
                    _ => gate,
                };
                out.push((gate, just));
            }
            if let Some(g) = self.gate_off(gate, aggregates, k) {
                self.submitted_items(k, Some(g), out);
            }
        }
    }

    /// The port of `c`'s plan wired as its check work's credit
    /// ([`AggOp::CheckWorkCredit`]), with the port of whether it
    /// suppresses its answers' buttons; None for a component whose plan
    /// has none (a copy's aliases its referent's).
    fn check_work_credit_port(&self, c: Self::C) -> Option<(usize, u8)> {
        self.plan_props(c)?
            .iter()
            .enumerate()
            .find_map(|(pi, p)| match p {
                Source::Flow(Flow::Aggregate(Aggregate {
                    op: AggOp::CheckWorkCredit { suppress },
                    ..
                })) => Some((pi, *suppress)),
                _ => None,
            })
    }

    /// Every container's `creditAchievedForCheckWork` (ADR 0097), as
    /// [`AggOp::CheckWorkCredit`] says; `root` is the document's.
    fn check_work_credits(&mut self, root: Self::C) {
        for c in self.all_components() {
            let Some((pi, suppress)) = self.check_work_credit_port(c) else {
                continue;
            };
            let s = self.port(c, pi);
            let fill = self.check_work_credit(c, root, s, usize::from(suppress));
            self.fill(s, AggOp::CheckWorkCredit { suppress }, fill);
        }
    }

    /// `c`'s check work credit, at node `s`: see [`AggOp::CheckWorkCredit`].
    fn check_work_credit(
        &mut self,
        c: Self::C,
        root: Self::C,
        s: Self::N,
        suppress: usize,
    ) -> Fill<Self::N> {
        let missing = crate::program::MISSING;
        let own = match c == root {
            true => Aggregates::Always,
            false => self.aggregates_scores(c),
        };
        if !own.ever() {
            return Fill::Const(missing);
        }
        let mut items = Vec::new();
        let mut aggregating = Aggregates::Never;
        self.check_work_items(c, None, &mut items, &mut aggregating);
        if items.iter().any(|&(_, _, cr)| self.deeper(c, cr)) {
            self.mark_counted(s);
        }
        if items.is_empty() {
            return Fill::Counted(missing);
        }
        let one = self.constant_node(1.0);
        let zero = self.constant_node(0.0);
        let weighted = items.iter().map(|&(_, w, cr)| (w, cr)).collect();
        let unit = items
            .iter()
            .map(|&(g, _, cr)| (g.unwrap_or(one), cr))
            .collect();
        let (by_weight, total) = self.weighted_mean(c, weighted).expect("an item");
        let (by_one, _) = self.weighted_mean(c, unit).expect("an item");
        let weighs = self.op_at(c, OpSpec::Lt, vec![zero, total]);
        let pick = self.op_at(c, OpSpec::Add, vec![weighs, one]);
        let mean = self.op_at(
            c,
            OpSpec::Vec(VecOp::Choose { n: 2 }),
            vec![pick, by_one, by_weight],
        );
        let suppress = self.port(c, suppress);
        let needs = match aggregating {
            Aggregates::Always => suppress,
            _ => {
                let mut wanted = self.op_at(c, OpSpec::Not, vec![weighs]);
                if let Aggregates::While(on) = aggregating {
                    wanted = self.op_at(c, OpSpec::Max, vec![wanted, on]);
                }
                self.op_at(c, OpSpec::Min, vec![suppress, wanted])
            }
        };
        let needs = match own {
            Aggregates::While(on) => self.op_at(c, OpSpec::Min, vec![needs, on]),
            _ => needs,
        };
        let pick = self.op_at(c, OpSpec::Add, vec![needs, one]);
        let none = self.constant_node(missing);
        Fill::Op(OpSpec::Vec(VecOp::Choose { n: 2 }), vec![pick, none, mean])
    }

    /// Each scored item under `c`, as [`Self::scored_items`] finds them,
    /// as its gate, its gated weight and its check work's credit: an
    /// answer's credit, an aggregating container's own check work credit
    /// when it has one, else its credit. `aggregating` is whether one is
    /// such a container.
    fn check_work_items(
        &mut self,
        c: Self::C,
        gate: Option<Self::N>,
        out: &mut Vec<CheckWorkItem<Self::N>>,
        aggregating: &mut Aggregates<Self::N>,
    ) {
        for k in self.children_of(c) {
            let aggregates = self.aggregates_scores(k);
            if self.is_unscored(k) {
                continue;
            }
            if self.type_of(k).plays(Role::Refused) {
                let one = self.constant_node(1.0);
                let zero = self.constant_node(0.0);
                let weight = self.gate_by(gate, one, k);
                out.push((gate, weight, zero));
                continue;
            }
            let (weight, credit) = match self.type_of(k).scored() {
                Some(Scored::Skip) => continue,
                Some(Scored::Item { credit, weight, .. }) => {
                    let credit = self.item_credit(k, credit);
                    (self.port(k, weight), credit)
                }
                Some(Scored::Aggregates { weight, .. }) if aggregates.ever() => {
                    *aggregating = match (*aggregating, aggregates) {
                        (Aggregates::While(a), Aggregates::While(b)) => {
                            Aggregates::While(self.op_at(c, OpSpec::Max, vec![a, b]))
                        }
                        (Aggregates::Never, a) => a,
                        (a @ Aggregates::Always, _) | (_, a) => a,
                    };
                    let credit = self.credit_slots(k).0;
                    let credit = match self.check_work_credit_port(k) {
                        Some((pi, _)) => {
                            let own = self.port(k, pi);
                            self.op_at(k, OpSpec::NanTo, vec![own, credit])
                        }
                        None => credit,
                    };
                    (self.port(k, weight), credit)
                }
                _ => {
                    let g = self.gate_through(gate, k);
                    self.check_work_items(k, g, out, aggregating);
                    continue;
                }
            };
            let weight = self.gate_by(gate, weight, k);
            let shown = match aggregates {
                Aggregates::While(on) => Some(self.gate_by(gate, on, k)),
                _ => gate,
            };
            out.push((shown, weight, credit));
            if let Some(g) = self.gate_off(gate, aggregates, k) {
                self.check_work_items(k, Some(g), out, aggregating);
            }
        }
    }

    /// Every component of a type with a [`StepGate`] (ADR 0062), with its
    /// steps, each with the cases around it.
    fn stepped(&mut self) -> Vec<Stepped<Self::C, Self::N>> {
        // The gated components among a list's items, whose steps are only
        // the items: what the list doesn't draw is no step, and holds
        // nothing back (section.as-list, #5658).
        let mut in_list = Vec::new();
        for c in self.all_components() {
            if self.numbered_flag(c, |n| n.as_list) {
                self.gated_within(c, &mut in_list);
            }
        }
        let mut out = Vec::new();
        for c in self.all_components() {
            let Some(gate) = self.type_of(c).step_gate() else {
                continue;
            };
            let mut steps = Vec::new();
            self.steps_of(c, &gate, None, &mut steps);
            if in_list.contains(&c) {
                steps.retain(|&(k, _)| self.is_list_entry(k));
            }
            out.push((c, steps));
        }
        out
    }

    /// The gated components among `c`'s children, looked through what
    /// passes a list's items on and through the gated ones.
    fn gated_within(&self, c: Self::C, out: &mut Vec<Self::C>) {
        for k in self.children_of(c) {
            let ty = self.type_of(k);
            if ty.step_gate().is_some() {
                out.push(k);
                self.gated_within(k, out);
            } else if ty.passes_list_items() {
                self.gated_within(k, out);
            }
        }
    }

    /// Whether a list draws `k` among its items: a numbered component (a
    /// division, an aside), or one that passes the items on.
    fn is_list_entry(&self, k: Self::C) -> bool {
        let ty = self.type_of(k);
        ty.def().numbered.is_some() || ty.passes_list_items() || ty.step_gate().is_some()
    }

    /// The steps under `c` of a type gated by `gate`, in document order,
    /// each with the product of the cases between it and that type: the
    /// component children, looked through the structure, but the types
    /// that are no step and the messages.
    fn steps_of(
        &mut self,
        c: Self::C,
        gate: &StepGate,
        case: Option<Self::N>,
        out: &mut Vec<GatedStep<Self::C, Self::N>>,
    ) {
        for k in self.children_of(c) {
            let ty = self.type_of(k);
            if gate.skip.contains(&ty) || ty == gate.message {
                continue;
            }
            match ty.structure_kind() {
                Some(StructureKind::Gate { .. }) => {
                    let g = self.gate_through(case, k);
                    self.steps_of(k, gate, g, out);
                }
                Some(StructureKind::Repeat { .. } | StructureKind::Transparent { .. }) => {
                    self.steps_of(k, gate, case, out);
                }
                None => out.push((k, case)),
            }
        }
    }

    /// `c`'s `completed`: how many of its leading steps are complete, a
    /// step in an inactive case skipped. A step is complete when its
    /// progress credit is 1, or when it holds nothing scored.
    fn completed(&mut self, c: Self::C, steps: &[GatedStep<Self::C, Self::N>]) {
        let gate = self.type_of(c).step_gate().expect("a gated type");
        let one = self.constant_node(1.0);
        // Whether every step so far is complete; None while it is 1.
        let mut leading: Option<Self::N> = None;
        let mut known = 0.0;
        let mut terms = Vec::new();
        let mut deeper = false;
        for &(k, case) in steps {
            deeper |= self.deeper_comp(c, k);
            let complete = self
                .step_progress(k)
                .map(|p| self.op_at(c, OpSpec::Eq, vec![p, one]));
            // A step in an inactive case holds nothing back.
            let complete = match (complete, case) {
                (Some(x), Some(g)) => {
                    let out = self.op_at(c, OpSpec::Not, vec![g]);
                    Some(self.op_at(c, OpSpec::Max, vec![x, out]))
                }
                (x, _) => x,
            };
            leading = match (leading, complete) {
                (l, None) => l,
                (None, Some(x)) => Some(x),
                (Some(l), Some(x)) => Some(self.op_at(c, OpSpec::Mul, vec![l, x])),
            };
            match (leading, case) {
                (None, None) => known += 1.0,
                (Some(x), None) | (None, Some(x)) => terms.push(x),
                (Some(l), Some(g)) => terms.push(self.op_at(c, OpSpec::Mul, vec![l, g])),
            }
        }
        let s = self.port(c, gate.completed);
        if deeper {
            self.mark_counted(s);
        }
        let Some((&first, rest)) = terms.split_first() else {
            self.fill(s, AggOp::Completed, Fill::Counted(known));
            return;
        };
        let mut sum = first;
        for &x in rest {
            sum = self.op_at(c, OpSpec::Add, vec![sum, x]);
        }
        let total = if known == 0.0 {
            Fill::Alias(sum)
        } else {
            let k = self.constant_node(known);
            Fill::Op(OpSpec::Add, vec![sum, k])
        };
        self.fill(s, AggOp::Completed, total);
    }

    /// The progress credit of step `k`: an answer's, an aggregating
    /// section's or a gated type's own, else the mean over the scored
    /// items it holds; None for a step that holds none, which is complete
    /// once reached.
    fn step_progress(&mut self, k: Self::C) -> Option<Self::N> {
        let ty = self.type_of(k);
        match ty.scored() {
            Some(Scored::Skip) => return None,
            Some(Scored::Item {
                credit,
                hand_graded,
                responded,
                ..
            }) => {
                return Some(match self.item_progress(k, hand_graded, responded) {
                    Some(progress) => progress,
                    None => self.item_credit(k, credit),
                });
            }
            _ => {}
        }
        // A step holding nothing scored is complete once reached, whatever
        // progress it shows (none, its heading not started).
        let mut items = Vec::new();
        self.scored_items(k, None, &mut items);
        if items.is_empty() {
            return None;
        }
        if matches!(ty.scored(), Some(Scored::Aggregates { .. }))
            && matches!(self.aggregates_scores(k), Aggregates::Always)
        {
            return self.progress_slot(k);
        }
        if ty.step_gate().is_some() {
            return self.progress_slot(k);
        }
        let pairs = items.iter().map(|i| (i.weight, i.progress)).collect();
        self.mean_credit(k, pairs)
    }

    /// Number the sections of the document `root`, and its equations.
    fn number_all(&mut self, root: Self::C) {
        let mut seq = self.fresh_seq(root);
        // Only the document's own start where the host says (#3996).
        let start = self.counters_start();
        seq.div.known = start.sections;
        seq.blocks.known = start.blocks;
        if let Some(items) = seq.items.as_mut() {
            items.counter.known = start.items;
        }
        self.number_sections(root, None, &mut seq);
        let mut counters = [Counter::default(), Counter::default(), Counter::default()];
        self.number_equations(root, None, &mut counters);
        self.unnumbered_off_the_tree(root);
    }

    /// An equation, figure or footnote the tree from `root` doesn't reach
    /// (an `<md>`'s rows written as a value, in a `<number>` or a `<math>`):
    /// no number, as one not numbered, where its view reads one.
    fn unnumbered_off_the_tree(&mut self, root: Self::C) {
        let counted = |ty: ComponentType| {
            COUNTED
                .iter()
                .any(|&(over, _, _)| ty.aggregate_prop(AggOp::Count, over).is_some())
        };
        if !self.any_component(&counted) {
            return;
        }
        let mut reached = crate::fx::HashSet::default();
        let mut stack = vec![root];
        while let Some(c) = stack.pop() {
            if reached.insert(c) {
                stack.extend(self.children_of(c));
            }
        }
        for c in self.all_components() {
            if reached.contains(&c) || !self.is_own(c) {
                continue;
            }
            let ty = self.type_of(c);
            for (over, _, _) in COUNTED {
                if let Some(number) = ty.aggregate_prop(AggOp::Count, over) {
                    let s = self.port(c, number);
                    self.fill(s, AggOp::Count, Fill::Const(f64::NAN));
                }
            }
        }
    }

    /// The sequences `c` numbers its children in, from 1: the divisions',
    /// and its list items' when one of its children is one (ADR 0054).
    fn fresh_seq(&self, c: Self::C) -> Seq<Self::N> {
        let as_list = self.numbered_flag(c, |n| n.as_list);
        Seq {
            div: Counter::default(),
            blocks: Counter::default(),
            items: (as_list || self.has_list_item(c)).then(Items::default),
            as_list,
        }
    }

    /// Whether `c`'s type declares the constant 0/1 prop `prop` of its
    /// [`Numbered`], and it is on.
    fn numbered_flag(&self, c: Self::C, prop: fn(&Numbered) -> Option<usize>) -> bool {
        let Some(n) = self.type_of(c).def().numbered else {
            return false;
        };
        prop(&n).is_some_and(|p| self.flag_on(c, p))
    }

    /// Whether numbered `c` is a titled block by its `label`
    /// (PROPERTIES-2.2).
    fn is_block(&self, c: Self::C) -> bool {
        let Some(n) = self.type_of(c).def().numbered else {
            return false;
        };
        self.const_of(c, n.label)
            .is_some_and(|l| l >= 0.0 && (n.block)(l as usize))
    }

    /// Whether a child of `c`, looked through the structure, is always a
    /// list item (a `<part>`).
    fn has_list_item(&self, c: Self::C) -> bool {
        self.children_of(c).into_iter().any(|k| {
            if self.type_of(k).passes_list_items() {
                self.has_list_item(k)
            } else {
                self.numbered_flag(k, |n| n.list_item)
            }
        })
    }

    /// Number the sections among the children of `c`, counting through the
    /// containers expanded in place and, for the divisions, through those
    /// that pass their sequence through (ADR 0054); `gate` is the product
    /// of the cases between `c` and the component whose children the
    /// divisions are counted among.
    fn number_sections(&mut self, c: Self::C, gate: Option<Self::N>, seq: &mut Seq<Self::N>) {
        for k in self.children_of(c) {
            // What `$v` shows of a repeat's item is numbered; the item,
            // never drawn, takes no place among the sections: what it
            // holds is numbered apart, as a sequence of its own (#4346).
            if self.is_iteration_item(k) {
                let mut apart = self.fresh_seq(k);
                self.number_sections(k, gate, &mut apart);
                continue;
            }
            let ty = self.type_of(k);
            match ty.structure_kind() {
                Some(StructureKind::Gate { .. }) => {
                    let g = self.gate_through(gate, k);
                    let items_gate = seq.items.as_ref().map(|i| i.gate);
                    if let Some(i) = seq.items.as_mut() {
                        i.gate = if i.gate == gate {
                            g
                        } else {
                            self.gate_through(i.gate, k)
                        };
                    }
                    self.number_sections(k, g, seq);
                    if let (Some(i), Some(ig)) = (seq.items.as_mut(), items_gate) {
                        i.gate = ig;
                    }
                }
                Some(StructureKind::Repeat { .. }) => self.number_through_repeat(k, gate, seq),
                // A collect that follows the counts of the repeats it
                // gathers from.
                Some(StructureKind::Transparent { .. }) if self.follows_counts_of(k) => {
                    self.number_through_repeat(k, gate, seq)
                }
                Some(StructureKind::Transparent { .. }) => {
                    // A build numbers what a load-time choice's picks
                    // hold, and what follows them by how many they hold.
                    let picks = self.picks_vary(k);
                    if picks {
                        seq.div.varies = true;
                        seq.blocks.varies = true;
                        if let Some(i) = seq.items.as_mut() {
                            i.counter.varies = true;
                        }
                    }
                    let marks = Self::marks(seq);
                    self.number_sections(k, gate, seq);
                    if picks {
                        self.passed(seq, marks, k);
                    }
                }
                // A sort's or a shuffle's sections continue the sequence,
                // each numbered by its place in the order shown (#5786,
                // #5787).
                None if ty.reads_literals_as_math() => self.number_in_shown_order(k, gate, seq),
                // A page: both sequences continue through it (ADR 0058).
                None if ty.numbering() == Some(Numbering::PassesBoth) => {
                    self.number_sections(k, gate, seq)
                }
                None if ty.numbering() == Some(Numbering::PassesDivisions) => {
                    // The divisions inside continue the sequence; the list
                    // items inside are counted among themselves.
                    let inner = self.fresh_seq(k);
                    let items = std::mem::replace(&mut seq.items, inner.items);
                    let as_list = std::mem::replace(&mut seq.as_list, false);
                    self.number_sections(k, gate, seq);
                    seq.items = items;
                    seq.as_list = as_list;
                }
                None if ty.numbering() == Some(Numbering::Unnumbered) => {
                    // A proof, which bounds both: numbered as an item of a
                    // list (section.as-list, #5683), and with no number
                    // anywhere else, where it takes a place among any list
                    // items beside it.
                    let number = ty
                        .aggregate_prop(AggOp::Count, Collection::SectionsThrough)
                        .map(|number| self.port(k, number));
                    match (seq.items.as_mut(), number) {
                        (Some(i), Some(s)) if seq.as_list => {
                            let item_gate = i.gate;
                            self.take_number(&mut i.counter, s, item_gate, k);
                        }
                        (items, number) => {
                            if let Some(i) = items {
                                let item_gate = i.gate;
                                self.advance(&mut i.counter, item_gate, k);
                            }
                            if let Some(s) = number {
                                self.fill(s, AggOp::Count, Fill::Const(crate::program::MISSING));
                            }
                        }
                    }
                    let mut inner = self.fresh_seq(k);
                    self.number_sections(k, None, &mut inner);
                }
                None if ty
                    .aggregate_prop(AggOp::Count, Collection::SectionsThrough)
                    .is_some() =>
                {
                    let number = ty.aggregate_prop(AggOp::Count, Collection::SectionsThrough);
                    let s = self.port(k, number.expect("a numbered section"));
                    let list_item = seq.as_list || self.numbered_flag(k, |n| n.list_item);
                    // A titled block is numbered on the blocks' counter,
                    // and takes no place among the divisions
                    // (PROPERTIES-2.2).
                    if !list_item && self.is_block(k) {
                        self.take_number(&mut seq.blocks, s, gate, k);
                        if let Some(i) = seq.items.as_mut() {
                            let item_gate = i.gate;
                            self.advance(&mut i.counter, item_gate, k);
                        }
                        let mut inner = self.fresh_seq(k);
                        self.number_sections(k, None, &mut inner);
                        continue;
                    }
                    // A list item is numbered among the list items, and
                    // takes its place on its own counter all the same, a
                    // part on the blocks', as in the current core (#4091).
                    match seq.items.as_mut() {
                        Some(i) if list_item => {
                            let item_gate = i.gate;
                            self.take_number(&mut i.counter, s, item_gate, k);
                            if self.is_block(k) {
                                self.advance(&mut seq.blocks, gate, k);
                            } else {
                                self.advance(&mut seq.div, gate, k);
                            }
                        }
                        _ => {
                            self.take_number(&mut seq.div, s, gate, k);
                            if let Some(i) = seq.items.as_mut() {
                                let item_gate = i.gate;
                                self.advance(&mut i.counter, item_gate, k);
                            }
                        }
                    }
                    let mut inner = self.fresh_seq(k);
                    self.number_sections(k, None, &mut inner);
                }
                _ => {
                    let mut inner = self.fresh_seq(k);
                    self.number_sections(k, None, &mut inner);
                }
            }
        }
    }

    /// Number the sections among the children of sort or shuffle `o`,
    /// among the children counted by `seq`, in the order it shows them:
    /// each takes the number of its place there. Where some are not
    /// sections numbered among the divisions, in the order written.
    fn number_in_shown_order(&mut self, o: Self::C, gate: Option<Self::N>, seq: &mut Seq<Self::N>) {
        let kids = self.children_of(o);
        let sections: Option<Vec<Self::N>> = kids
            .iter()
            .map(|&k| {
                let number = self
                    .type_of(k)
                    .aggregate_prop(AggOp::Count, Collection::SectionsThrough)?;
                let plain = !seq.as_list
                    && self.type_of(k).numbering() != Some(Numbering::Unnumbered)
                    && !self.numbered_flag(k, |n| n.list_item)
                    && !self.is_block(k);
                plain.then(|| self.port(k, number))
            })
            .collect();
        let order = self
            .shown_order(o)
            .filter(|order| order.len() == kids.len());
        let (Some(sections), Some(order)) = (sections, order) else {
            return self.number_sections(o, gate, seq);
        };
        let n = kids.len();
        let start = Mark::of(&seq.div);
        for (i, (&k, &s)) in kids.iter().zip(&sections).enumerate() {
            // Its place shown, from 0: the k-th position that shows it.
            let written = self.constant_node((i + 1) as f64);
            let mut place: Option<Self::N> = None;
            for (j, &at) in order.iter().enumerate().skip(1) {
                let here = self.op_at(k, OpSpec::Eq, vec![at, written]);
                let j = self.constant_node(j as f64);
                let term = self.op_at(k, OpSpec::Mul, vec![here, j]);
                place = Some(match place {
                    None => term,
                    Some(p) => self.op_at(k, OpSpec::Add, vec![p, term]),
                });
            }
            let mut counter = Counter {
                known: start.known,
                before: match (start.before, place) {
                    (Some(b), Some(p)) => Some(self.op_at(k, OpSpec::Add, vec![b, p])),
                    (b, p) => b.or(p),
                },
                follows: seq.div.follows,
                numbered: Vec::new(),
                varies: seq.div.varies,
                counts: seq.div.counts.clone(),
            };
            self.set_number(s, &counter);
            counter.numbered.clear();
            seq.div.numbered.push(s);
            if let Some(i) = seq.items.as_mut() {
                let item_gate = i.gate;
                self.advance(&mut i.counter, item_gate, k);
            }
            let mut inner = self.fresh_seq(k);
            self.number_sections(k, None, &mut inner);
        }
        for &k in kids.iter().take(n) {
            self.advance(&mut seq.div, gate, k);
        }
    }

    /// Number the sections inside repeat (or collect from repeats) `r`,
    /// among the children counted by `seq`. A section counted inside
    /// makes the numbers after `r` follow its count; one whose number
    /// follows a count inside `r` makes every number inside `r` follow.
    fn number_through_repeat(&mut self, r: Self::C, gate: Option<Self::N>, seq: &mut Seq<Self::N>) {
        let div = Mark::of(&seq.div);
        let blocks = Mark::of(&seq.blocks);
        let items = seq.items.as_ref().map(|i| Mark::of(&i.counter));
        let varies = std::mem::replace(&mut seq.div.varies, true);
        let blocks_varies = std::mem::replace(&mut seq.blocks.varies, true);
        let items_varies = seq
            .items
            .as_mut()
            .map(|i| std::mem::replace(&mut i.counter.varies, true));
        self.number_sections(r, gate, seq);
        seq.div.varies = varies;
        seq.blocks.varies = blocks_varies;
        if let (Some(i), Some(v)) = (seq.items.as_mut(), items_varies) {
            i.counter.varies = v;
        }
        let marks = (div, blocks, items);
        self.settle(&mut seq.div, div);
        self.settle(&mut seq.blocks, blocks);
        if let (Some(i), Some(mark)) = (seq.items.as_mut(), items) {
            self.settle(&mut i.counter, mark);
        }
        self.passed(seq, marks, r);
    }

    /// Where each counter of `seq` stands now.
    #[allow(clippy::type_complexity)]
    fn marks(seq: &Seq<Self::N>) -> (Mark<Self::N>, Mark<Self::N>, Option<Mark<Self::N>>) {
        (
            Mark::of(&seq.div),
            Mark::of(&seq.blocks),
            seq.items.as_ref().map(|i| Mark::of(&i.counter)),
        )
    }

    /// After structure `k` counted from `marks`: each counter it counted
    /// anything in lists `k`'s count, which the numbers it gives from here
    /// on depend on.
    #[allow(clippy::type_complexity)]
    fn passed(
        &mut self,
        seq: &mut Seq<Self::N>,
        marks: (Mark<Self::N>, Mark<Self::N>, Option<Mark<Self::N>>),
        k: Self::C,
    ) {
        let counts = self.count_nodes(k);
        if counts.is_empty() {
            return;
        }
        let (div, blocks, items) = marks;
        let changed =
            |c: &Counter<Self::N>, m: &Mark<Self::N>| c.known != m.known || c.before != m.before;
        if changed(&seq.div, &div) {
            seq.div.counts.extend(&counts);
        }
        if changed(&seq.blocks, &blocks) {
            seq.blocks.counts.extend(&counts);
        }
        if let (Some(i), Some(m)) = (seq.items.as_mut(), items)
            && changed(&i.counter, &m)
        {
            i.counter.counts.extend(&counts);
        }
    }

    /// After a repeat counted from `mark`: the numbers inside it follow
    /// the counts when one of them does, and the numbers after it when it
    /// counted anything.
    fn settle(&mut self, counter: &mut Counter<Self::N>, mark: Mark<Self::N>) {
        if counter.follows && !mark.follows {
            for &s in counter.numbered.get(mark.start..).unwrap_or_default() {
                self.mark_counted(s);
            }
        }
        if counter.known != mark.known || counter.before != mark.before {
            counter.follows = true;
        }
    }

    /// Wire `s`, a section's or an equation's `number`, as the next number
    /// `counter` gives, and count it, behind `gate`, made where `k` is.
    fn take_number(
        &mut self,
        counter: &mut Counter<Self::N>,
        s: Self::N,
        gate: Option<Self::N>,
        k: Self::C,
    ) {
        self.set_number(s, counter);
        counter.numbered.push(s);
        self.advance(counter, gate, k);
    }

    /// Number the equations and the figures inside `c` (`counters`, in
    /// that order), in document order, through every container, repeat
    /// and choice (ADR 0044, amended), each behind the cases around it: in
    /// one walk, as both count through everything. A copy's number is its
    /// original's: only an element's own is wired.
    fn number_equations(
        &mut self,
        c: Self::C,
        gate: Option<Self::N>,
        counters: &mut [Counter<Self::N>; 3],
    ) {
        for k in self.children_of(c) {
            let ty = self.type_of(k);
            // What a `<setup>` holds is numbered apart, as its sections
            // are: it takes no number among those shown (PROPERTIES-2.4).
            if ty.is_defined_not_shown() {
                let mut apart = [Counter::default(), Counter::default(), Counter::default()];
                self.number_equations(k, None, &mut apart);
                continue;
            }
            match ty.structure_kind() {
                Some(StructureKind::Gate { .. }) => {
                    let g = self.gate_through(gate, k);
                    self.number_equations(k, g, counters);
                }
                Some(StructureKind::Repeat { .. }) => {
                    self.equations_through_repeat(k, gate, counters)
                }
                Some(StructureKind::Transparent { .. }) if self.follows_counts_of(k) => {
                    self.equations_through_repeat(k, gate, counters)
                }
                kind => {
                    // A build numbers what a load-time choice's picks hold,
                    // and what follows them by how many they hold.
                    if matches!(kind, Some(StructureKind::Transparent { .. })) && self.picks_vary(k)
                    {
                        for counter in counters.iter_mut() {
                            counter.varies = true;
                        }
                    }
                    for (counter, (over, flag, follows)) in counters.iter_mut().zip(COUNTED) {
                        let number = ty.aggregate_prop(AggOp::Count, over);
                        if let Some(number) = number.filter(|_| self.is_own(k)) {
                            let s = self.port(k, number);
                            if self.counted_numbered(k, flag) {
                                self.take_number(counter, s, gate, k);
                            } else if let Some(on) = self.flag_followed(k, flag).filter(|_| follows)
                            {
                                // A flag given by a reference: counted
                                // behind it, as behind a case; its own
                                // number its planner shows only while on.
                                let g = self.gate_by(gate, on, k);
                                self.take_number(counter, s, Some(g), k);
                            } else {
                                // Not numbered: no number, and not counted.
                                self.fill(s, AggOp::Count, Fill::Const(f64::NAN));
                            }
                        }
                    }
                    self.number_equations(k, gate, counters);
                }
            }
        }
    }

    /// Number the equations and figures inside repeat (or collect from
    /// repeats) `r`, as [`Self::number_through_repeat`] numbers sections.
    fn equations_through_repeat(
        &mut self,
        r: Self::C,
        gate: Option<Self::N>,
        counters: &mut [Counter<Self::N>; 3],
    ) {
        let marks = [
            Mark::of(&counters[0]),
            Mark::of(&counters[1]),
            Mark::of(&counters[2]),
        ];
        let varies = [
            std::mem::replace(&mut counters[0].varies, true),
            std::mem::replace(&mut counters[1].varies, true),
            std::mem::replace(&mut counters[2].varies, true),
        ];
        self.number_equations(r, gate, counters);
        for ((counter, mark), varies) in counters.iter_mut().zip(marks).zip(varies) {
            counter.varies = varies;
            self.settle(counter, mark);
        }
    }

    /// The node of equation or figure `k`'s `flag` prop when it is no
    /// constant (given by a reference); None when it is one, or `k` has
    /// none.
    fn flag_followed(&mut self, k: Self::C, flag: &str) -> Option<Self::N> {
        let p = self.type_of(k).prop_index(flag)?;
        if self.const_of(k, p).is_some() {
            return None;
        }
        Some(self.port(k, p))
    }

    /// Whether equation or figure `k` is numbered: by its constant `flag`
    /// prop (an `<mrow>`'s, a figure's or a table's `numbered`), always
    /// when it has none (a `<men>`).
    fn counted_numbered(&self, k: Self::C, flag: &str) -> bool {
        self.type_of(k)
            .prop_index(flag)
            .is_none_or(|p| self.flag_on(k, p))
    }

    /// Component `c`'s join of its iterations' texts ([`AggOp::Texts`] or
    /// [`AggOp::TextsWith`] over [`Collection::Iterations`]): each item's
    /// default prop, separated by a space (or the separator named), joined
    /// in chunks of at most `CHUNK` (a `<lorem>`'s words,
    /// CORE-REQUESTS row 79), if it has one. Where the graph's one iteration
    /// stands for every iteration, a counted value. Walked with the
    /// tabulars' column counts ([`Self::num_columns_all`]), which list
    /// every component already.
    fn text_join(&mut self, c: Self::C) {
        let Some((pi, op, sep)) = self.plan_props(c).and_then(|props| {
            props.iter().enumerate().find_map(|(pi, p)| match p {
                Source::Flow(Flow::Aggregate(Aggregate {
                    op: op @ AggOp::Texts,
                    over: Collection::Iterations,
                })) => Some((pi, *op, crate::program::texts::Sep::Space)),
                Source::Flow(Flow::Aggregate(Aggregate {
                    op: op @ AggOp::TextsWith(sep),
                    over: Collection::Iterations,
                })) => Some((pi, *op, *sep)),
                _ => None,
            })
        }) else {
            return;
        };
        let s = self.port(c, pi);
        let mut deeper = false;
        let mut texts = Vec::new();
        for k in self.children_of(c) {
            deeper |= self.deeper_comp(c, k);
            let ty = self.type_of(k);
            // A spreadsheet's place, as its grid's formulas read it.
            let at = ty
                .prop_index(crate::components::containers::spreadsheet::placement::SHEET_TEXT)
                .or_else(|| ty.default_prop().and_then(|p| ty.prop_index(p)));
            if let Some(at) = at {
                texts.push(self.port(k, at));
            }
        }
        if deeper {
            self.mark_counted(s);
        }
        // A join of joins is the join: chunks joined by the same separator.
        let join = |n: usize| {
            OpSpec::Sym(crate::program::SymKind::JoinWith {
                n: byte(n),
                kinds: 0,
                sep,
            })
        };
        while texts.len() > CHUNK {
            texts = texts
                .chunks(CHUNK)
                .map(|chunk| self.op_at(c, join(chunk.len()), chunk.to_vec()))
                .collect();
        }
        let n = texts.len();
        self.fill(s, op, Fill::Op(join(n), texts));
    }

    /// Every tabular's `numColumns` ([`AggOp::NumColumns`],
    /// `tabular.num-columns`): the furthest column its rows reach, each
    /// row and each cell behind the cases around it, or its `<column>`s
    /// land at, whichever is larger. A row or a cell counted in a repeat
    /// makes it a counted value; one in a load-time choice's picks, a
    /// value the template graph does not hold.
    /// The same walk makes each component's join of its iterations'
    /// texts ([`Self::text_join`]).
    fn num_columns_all(&mut self) {
        for c in self.all_components() {
            self.text_join(c);
            let Some((pi, reach)) = self.plan_props(c).and_then(|props| {
                props.iter().enumerate().find_map(|(pi, p)| match p {
                    Source::Flow(Flow::Aggregate(Aggregate {
                        op: AggOp::NumColumns { reach },
                        ..
                    })) => Some((pi, *reach)),
                    _ => None,
                })
            }) else {
                continue;
            };
            let s = self.port(c, pi);
            // Read as the document runs where a `<column>`'s `colNum` is a
            // reference (#4032).
            let reached = self.const_of(c, usize::from(reach));
            let mut known = reached.filter(|r| !r.is_nan()).unwrap_or(0.0);
            let mut rows = Vec::new();
            let mut varies = false;
            self.table_rows(c, None, &mut rows, &mut varies);
            let mut deeper = false;
            let mut widths = Vec::new();
            if reached.is_none() {
                widths.push(self.port(c, usize::from(reach)));
            }
            for (row, gate) in rows {
                deeper |= self.deeper_comp(c, row);
                let mut width = (0.0, None);
                self.row_spans(row, None, &mut width, &mut deeper, &mut varies, c);
                let w = match (width.1, gate) {
                    (None, None) => {
                        known = known.max(width.0);
                        continue;
                    }
                    (None, Some(_)) => self.constant_node(width.0),
                    (Some(b), _) if width.0 == 0.0 => b,
                    (Some(b), _) => {
                        let k = self.constant_node(width.0);
                        self.op_at(row, OpSpec::Add, vec![b, k])
                    }
                };
                widths.push(self.gate_by(gate, w, row));
            }
            if deeper {
                self.mark_counted(s);
            }
            let fill = if widths.is_empty() && !varies {
                Fill::Counted(known)
            } else {
                let k = self.place(c, known, varies);
                widths.push(k);
                while widths.len() > 1 {
                    widths = widths
                        .chunks(CHUNK)
                        .map(|chunk| match chunk {
                            [one] => *one,
                            _ => self.op_at(
                                c,
                                OpSpec::Vec(VecOp::Reduce {
                                    op: crate::program::Reduction::Max,
                                    n: byte(chunk.len()),
                                }),
                                chunk.to_vec(),
                            ),
                        })
                        .collect();
                }
                Fill::Alias(widths[0])
            };
            self.fill(s, AggOp::NumColumns { reach }, fill);
        }
    }

    /// The rows of tabular `c`, through the structure around them, each
    /// with the product of the cases between it and the tabular; `varies`
    /// set when one is in a load-time choice's picks.
    fn table_rows(
        &mut self,
        c: Self::C,
        gate: Option<Self::N>,
        out: &mut Vec<(Self::C, Option<Self::N>)>,
        varies: &mut bool,
    ) {
        for k in self.children_of(c) {
            let ty = self.type_of(k);
            if ty.table_part() == Some(TablePart::Row) {
                out.push((k, gate));
                continue;
            }
            match ty.structure_kind() {
                Some(StructureKind::Gate { .. }) => {
                    let g = self.gate_through(gate, k);
                    self.table_rows(k, g, out, varies);
                }
                Some(_) => {
                    *varies |= self.picks_at_load(k);
                    self.table_rows(k, gate, out, varies);
                }
                None => {}
            }
        }
    }

    /// The columns the cells of `row` cover, through the structure around
    /// them: `width` holds a constant count and a node summing the spans of
    /// those behind a case, each times its gate.
    fn row_spans(
        &mut self,
        row: Self::C,
        gate: Option<Self::N>,
        width: &mut (f64, Option<Self::N>),
        deeper: &mut bool,
        varies: &mut bool,
        tabular: Self::C,
    ) {
        for k in self.children_of(row) {
            let ty = self.type_of(k);
            if ty.table_part() == Some(TablePart::Cell) {
                *deeper |= self.deeper_comp(tabular, k);
                // Read as the document runs where its `colSpan` is a
                // reference (#4032).
                let at = ty.prop_index("span");
                let span = at.map_or(Some(1.0), |p| self.const_of(k, p));
                match (gate, span) {
                    (None, Some(span)) => width.0 += span,
                    (gate, span) => {
                        let covers = match (span, at) {
                            (None, Some(p)) => self.port(k, p),
                            _ => self.constant_node(span.unwrap_or(1.0)),
                        };
                        let gated = match gate {
                            Some(g) => self.op_at(k, OpSpec::Mul, vec![g, covers]),
                            None => covers,
                        };
                        width.1 = Some(match width.1 {
                            None => gated,
                            Some(b) => self.op_at(k, OpSpec::Add, vec![b, gated]),
                        });
                    }
                }
                continue;
            }
            match ty.structure_kind() {
                Some(StructureKind::Gate { .. }) => {
                    let g = self.gate_through(gate, k);
                    self.row_spans(k, g, width, deeper, varies, tabular);
                }
                Some(_) => {
                    *varies |= self.picks_at_load(k);
                    self.row_spans(k, gate, width, deeper, varies, tabular);
                }
                None => {}
            }
        }
    }

    /// Count one more item in `counter`, behind `gate`, made where `k` is.
    fn advance(&mut self, counter: &mut Counter<Self::N>, gate: Option<Self::N>, k: Self::C) {
        match gate {
            None => counter.known += 1.0,
            Some(g) => {
                counter.before = Some(match counter.before {
                    None => g,
                    Some(b) => self.op_at(k, OpSpec::Add, vec![b, g]),
                })
            }
        }
    }
}

/// Where in its plan a rigid shape over its iterations' points has its
/// instruction ([`AggOp::Rigid`]), and how it moves.
pub(crate) fn rigid_opts((at, p): (usize, &Source)) -> Option<(usize, crate::program::RigidOpts)> {
    match p {
        Source::Flow(Flow::Aggregate(Aggregate {
            op: AggOp::Rigid(opts),
            ..
        })) => Some((at, *opts)),
        _ => None,
    }
}

/// The port holding what a vertex of such a shape is given, where `p` is
/// one of its coordinates ([`AggOp::RigidVertex`]).
pub(crate) fn rigid_vertex(p: &Source) -> Option<usize> {
    match p {
        Source::Flow(Flow::Aggregate(Aggregate {
            op: AggOp::RigidVertex { given },
            ..
        })) => Some(usize::from(*given)),
        _ => None,
    }
}

/// The tuple of a point's coordinates, as many as it has (its count, then
/// each: `ComponentType::counted_coords`), one alone its number.
pub(crate) const COUNTED_TUPLE: crate::program::OpSpec =
    crate::program::OpSpec::Sym(crate::program::SymKind::LiveList {
        n: 4,
        width: 1,
        bracket: crate::sym::Bracketed::Alone(crate::sym::Shape::Tuple),
        kinds: 0,
    });
