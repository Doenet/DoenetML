//! The session: what a student's session accumulates and every build of
//! the document reads, so state survives a rebuild. A build reads the
//! session and returns the next one, so a failed rebuild leaves the
//! document as it was. The math the session's values are handles into is
//! a [`MathStore`], which the document owns beside it and lends to each
//! build.

use crate::fx::{HashMap, HashSet};
use std::sync::Arc;

use crate::build::{ScopeId, ScopeTable, TemplateSlot};
use crate::compile::ir::ElemKey;
use crate::compile::ir::expr::ExprId;
use crate::dast::NodeId;
use crate::document::Built;
use crate::program::Post;
use crate::sym::{Engine, Handle};

/// What survives every build of a document.
#[derive(Debug, Clone, Default)]
pub struct Session {
    /// The document seed load-time choices draw from.
    pub seed: u64,
    /// The variant the load picked, when it asked for one (ADR 0085): its
    /// name and seed, and with unique variants what every load-time choice
    /// picks. Every build reads it.
    pub variant: Option<Arc<crate::compile::variants::ChosenVariant>>,
    /// Curves sample through the engine, not compiled tapes. Only with the
    /// `testing` feature.
    #[cfg(feature = "testing")]
    pub sample_with_engine: bool,
    /// Every scope any build has made; ids are stable for the session.
    pub scopes: ScopeTable,
    /// `values[scope][template slot]`: the last value of every essential
    /// cell that has existed. Rows fill lazily.
    pub values: Arc<Vec<Vec<Option<f64>>>>,
    /// The count every repeat that has existed last asked for.
    pub counts: Arc<Counts>,
    /// Restored values whose scope no build has stamped yet, by (scope,
    /// element key, position).
    pub parked: HashMap<(ScopeId, ElemKey, u32), Parked>,
    /// What a student changed in a scope the last build did not make, or
    /// saved state holds for one no build has made yet, by (scope, element
    /// key, position): the entry it is saved as (#3795).
    pub withheld: Arc<HashMap<(ScopeId, ElemKey, u32), serde_json::Value>>,
    /// Every essential value a request has written or saved state restored,
    /// by (scope, template slot), whether or not it equals its default.
    pub touched: Arc<HashSet<(ScopeId, TemplateSlot)>>,
    /// Every copy with state that is made (ADR 0056), by its scope and
    /// element key: it took its referent's state when it was first shown.
    pub made: Arc<HashSet<(ScopeId, ElemKey)>>,
    /// The answers just submitted when the tick being made rebuilds, by
    /// their `justSubmitted`'s (scope, template slot): for each, how many
    /// cells its credit read before, or none for one the tick submits
    /// (`Document::credit_stores`). Empty between ticks.
    pub(crate) submitted: Arc<HashMap<(ScopeId, TemplateSlot), Option<usize>>>,
    /// Strings interned since load, appended after every build's own
    /// table.
    pub runtime_strings: Vec<String>,
    /// What students have typed into text inputs, held beside ids of its
    /// own instead of interned (`program::Typed`).
    pub typed: Arc<crate::program::Typed>,
    /// The constant pool: the document constants every build has made, one
    /// cell per distinct value, at the front of every build's cells. It
    /// only grows, so a document constant's cell is the same in every build.
    pub(crate) pool: Arc<Pool>,
    /// How many components and slots the last build made.
    pub(crate) last_build: (usize, usize),
}

/// The math a session's values are handles into: the symbolic engine and
/// the handle of each constant expression of the source. The document
/// owns it and lends it to each build (`&mut`), which may add to it. Both
/// only grow, so a handle stays valid for the session, and a failed
/// rebuild, which may have added to it, leaves every handle the document
/// holds valid.
#[derive(Debug, Clone, Default)]
pub struct MathStore {
    /// The symbolic engine every math value is a handle into.
    pub engine: Engine,
    /// The handle in `engine` of each constant expression of the source
    /// (a math text with no cell leaves), its [`Post`] applied, by
    /// (expression, post).
    pub(crate) constants: HashMap<(ExprId, Post), Handle>,
}

impl Session {
    /// How many slots the last build made: what a test measures of the
    /// ports a build elides (ADR 0123).
    #[cfg(feature = "testing")]
    pub fn slots_built(&self) -> usize {
        self.last_build.1
    }

    /// The session of a document about to load.
    pub fn new(seed: u64) -> Session {
        Session {
            seed,
            ..Session::default()
        }
    }

    /// Record a document's essential values (its essential cells and
    /// their keys), so the next build carries them.
    pub fn record(&mut self, slots: &[(ScopeId, TemplateSlot)], cells: &[f64]) {
        let values = Arc::make_mut(&mut self.values);
        // Never shrink: `restore_state` may have parked values for scopes
        // the table has not made yet.
        if values.len() < self.scopes.len() {
            values.resize(self.scopes.len(), Vec::new());
        }
        for (&(scope, slot), &v) in slots.iter().zip(cells) {
            let row = &mut values[scope.index()];
            if row.len() <= slot.index() {
                row.resize(slot.index() + 1, None);
            }
            row[slot.index()] = Some(v);
        }
    }

    /// Forget every value carried for `scope`: an iteration a rebuild
    /// dropped that is made anew when brought back (#3799).
    pub(crate) fn forget(&mut self, scope: ScopeId) {
        if let Some(row) = Arc::make_mut(&mut self.values).get_mut(scope.index()) {
            row.clear();
        }
    }

    /// The value carried for `(scope, slot)`, if any.
    pub(crate) fn carried(&self, scope: ScopeId, slot: TemplateSlot) -> Option<f64> {
        self.values
            .get(scope.index())
            .and_then(|row| row.get(slot.index()).copied().flatten())
    }

    /// The heap memory the session holds, in bytes.
    pub fn heap_bytes(&self) -> usize {
        self.scopes.heap_bytes()
            + self
                .values
                .iter()
                .map(|r| r.capacity() * 16 + 24)
                .sum::<usize>()
            + self.counts.0.capacity() * 24
            + self.touched.capacity() * 8
    }
}

/// The constant pool: each document constant's value and type, by its
/// position, which is its cell in every build.
#[derive(Debug, Clone, Default)]
pub struct Pool {
    values: Vec<(f64, crate::ValueType)>,
    /// The position of each (type, bits).
    at: HashMap<(crate::ValueType, u64), u32>,
}

impl Pool {
    /// How many cells the pool holds.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Whether the pool holds no cell.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Each pooled value and its type, by its position.
    pub(crate) fn values(&self) -> &[(f64, crate::ValueType)] {
        &self.values
    }

    /// The position of `v`, a value of type `ty`, if the pool holds it.
    pub(crate) fn find(&self, v: f64, ty: crate::ValueType) -> Option<usize> {
        self.at.get(&(ty, v.to_bits())).map(|&i| i as usize)
    }

    /// The position of `v`, appended when the pool lacks it.
    pub(crate) fn insert(&mut self, v: f64, ty: crate::ValueType) -> usize {
        let next = self.values.len() as u32;
        let i = *self.at.entry((ty, v.to_bits())).or_insert(next);
        if i == next {
            self.values.push((v, ty));
        }
        i as usize
    }
}

/// A restored value waiting for the build that stamps its scope.
#[derive(Debug, Clone, Copy)]
pub struct Parked {
    /// The value to restore.
    pub value: f64,
    /// The type it was saved as: it goes only into a cell of that type.
    pub ty: crate::ValueType,
    /// For view state, the default it had when saved.
    pub view_default: Option<f64>,
}

impl Parked {
    /// Whether it goes into a cell of type `ty` whose default is `default`.
    pub fn fits(&self, ty: crate::ValueType, default: f64) -> bool {
        self.ty == ty && self.view_default.is_none_or(|d| same(d, default))
    }
}

/// Equal, or both NaN.
pub(crate) fn same(a: f64, b: f64) -> bool {
    a == b || (a.is_nan() && b.is_nan())
}

/// How many iterations each repeat is stamped with, by (scope, node).
#[derive(Debug, Clone, Default)]
pub struct Counts(HashMap<(ScopeId, NodeId), u32>);

impl Counts {
    /// What `built`'s count cells ask for, over the counts `session`
    /// keeps for repeats it no longer has.
    pub fn of(built: &Built, session: &Session) -> Counts {
        let mut counts = (*session.counts).clone();
        for r in &built.structure.repeats {
            counts.0.insert((r.scope, r.node), built.repeat_count(r));
        }
        for g in &built.structure.gates {
            counts.set(g.scope, NodeId::NONE, built.case_shown(g).into());
        }
        for l in &built.structure.lengths {
            counts.set(l.key.0, l.key.1, built.live_length(l));
        }
        for w in &built.structure.weights {
            counts.set(w.key.0, w.key.1, built.weight(w));
        }
        for i in &built.structure.indexed {
            counts.set(i.key.0, i.key.1, built.indexed_present(i).into());
        }
        counts
    }

    /// The counts by the nodes `to` gives, those of another compile; one it
    /// has no node for is left out.
    pub(crate) fn rekeyed(&self, to: impl Fn(NodeId) -> Option<NodeId>) -> Counts {
        Counts(
            (self.0.iter())
                .filter_map(|(&(scope, node), &n)| Some(((scope, to(node)?), n)))
                .collect(),
        )
    }

    /// Stamp repeat element `node` in `scope` with `n` iterations, whatever
    /// its count cell says.
    pub fn set(&mut self, scope: ScopeId, node: NodeId, n: u32) {
        self.0.insert((scope, node), n);
    }

    /// Whether a collect gathers through the case whose content is in
    /// `scope`: kept as a count of the scope itself, which no node has.
    pub(crate) fn gathers_through(&self, scope: ScopeId) -> bool {
        self.get(scope, NodeId::NONE) != 0
    }

    pub(crate) fn get(&self, scope: ScopeId, node: NodeId) -> u32 {
        self.0.get(&(scope, node)).copied().unwrap_or(0)
    }
}
