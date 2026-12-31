//! What a build made of the document's shape: the repeats it expanded and
//! the keys of its essential cells ([`Structure`]), stored on the
//! [`Document`](crate::Document), and the scope table, which the
//! [`Session`](super::Session) keeps across builds.

use crate::fx::HashMap;

use crate::compile::ir::ElemKey;
pub use crate::compile::ir::TemplateSlot;
use crate::dast::NodeId;
use crate::index::CompIdx;

crate::index::index_type! {
    /// A name scope: 0 is the document, every other scope is one iteration
    /// of a repeat; a position in the session's [`ScopeTable`].
    pub struct ScopeId;
}

impl ScopeId {
    /// The document's own scope.
    pub const DOCUMENT: ScopeId = ScopeId::new(0);
}

/// One expanded `<repeatForSequence>`.
#[derive(Debug, Clone)]
pub struct Repeat {
    /// The repeat's component.
    pub comp: CompIdx,
    /// The repeat's element in the source.
    pub node: NodeId,
    /// Scope the repeat element sits in.
    pub scope: ScopeId,
    /// One scope per iteration, in order.
    pub iter_scopes: Vec<ScopeId>,
    /// Iterations the build used; a differing `count` cell triggers a rebuild.
    pub iterations: u32,
}

/// A case a `<collect>` gathers through (#3848): what the case holds is
/// gathered only while it is shown, so a change of that rebuilds.
#[derive(Debug, Clone, Copy)]
pub struct Gate {
    /// The case's component.
    pub case: CompIdx,
    /// The scope of what it holds, which names it in every build.
    pub scope: ScopeId,
    /// Whether the build gathered through it.
    pub open: bool,
}

/// A list whose live length a value gives, whose entries a `<collect>`
/// gathers: only the live ones, so a change of the length rebuilds. Or a
/// select whose `numToSelect` a value gives, which picks as many.
#[derive(Debug, Clone, Copy)]
pub struct Length {
    /// The list's component.
    pub list: CompIdx,
    /// The prop that holds the length.
    pub prop: usize,
    /// The scope and the element that name it in every build: its own, or
    /// for a copy those of the list it copies.
    pub key: (ScopeId, NodeId),
    /// How many entries the build gathered from, or options it picked.
    pub gathered: u32,
}

/// An indexed reference a `<collect>` gathers (`$l[$i]`), or gathers
/// through: only while what it names exists, so a change of that rebuilds
/// (#5039).
#[derive(Debug, Clone, Copy)]
pub struct Indexed {
    /// The cell that holds 1 while it exists.
    pub present: crate::document::CellIdx,
    /// The scope it is read in and the reference, which name it in every
    /// build.
    pub key: (ScopeId, NodeId),
    /// Whether the build gathered it.
    pub open: bool,
}

/// An option's weight a select drew by whose value its scope or the
/// document's variant decides: a build that drew by another draws again
/// (#5805).
#[derive(Debug, Clone, Copy)]
pub struct Weight {
    /// The cell that holds it.
    pub cell: crate::document::CellIdx,
    /// The select's scope and the element that writes it, which name it in
    /// every build.
    pub key: (ScopeId, NodeId),
    /// The weight the build drew by ([`Weight::bits`]).
    pub drawn: u32,
}

impl Weight {
    /// Weight `v` as a build keeps it among its counts; one that is no
    /// positive number is 0.
    pub fn bits(v: f64) -> u32 {
        let w = v as f32;
        if w > 0.0 && w.is_finite() {
            w.to_bits()
        } else {
            0
        }
    }
}

/// A reference site as built (a core API `showReference`, ADR 0120): the
/// site, by its place in the DAST's sites, the component it stands in as
/// if its last child (in the iteration it is in), and the component the
/// reference makes, which no component lists among its children.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiteComp {
    /// The site.
    pub site: u32,
    /// The component it stands in; `NONE` for a repeat's iteration, which
    /// is no component.
    pub at: CompIdx,
    /// The scope it is built in: the iteration's, for one that stands in
    /// an iteration.
    pub scope: ScopeId,
    /// What it makes.
    pub comp: CompIdx,
}

/// Every scope a build has made: (parent scope, repeat or choice element,
/// 1-based position) per scope, indexed by [`ScopeId`]; entry 0 is the
/// document. Ids are stable across rebuilds: the table only grows.
#[derive(Debug, Clone)]
pub struct ScopeTable {
    entries: Vec<(ScopeId, NodeId, u32)>,
    index: HashMap<(ScopeId, NodeId, u32), ScopeId>,
}

impl Default for ScopeTable {
    fn default() -> Self {
        ScopeTable {
            entries: vec![(ScopeId::NONE, NodeId::NONE, 0)],
            index: HashMap::default(),
        }
    }
}

impl ScopeTable {
    /// The id of position `k` of element `node` under `parent`, created on
    /// first use.
    pub fn get_or_insert(&mut self, parent: ScopeId, node: NodeId, k: u32) -> ScopeId {
        if let Some(&s) = self.index.get(&(parent, node, k)) {
            return s;
        }
        self.entries.push((parent, node, k));
        let s = ScopeId::from_index(self.entries.len() - 1);
        self.index.insert((parent, node, k), s);
        s
    }

    /// The table of another compile: each scope keeps its id and is what
    /// `to` says of it there. One that has no place there keeps its id, and
    /// no build finds it.
    pub(crate) fn rekeyed(&self, to: &[Option<(ScopeId, NodeId, u32)>]) -> ScopeTable {
        let mut table = ScopeTable {
            entries: self.entries.clone(),
            index: HashMap::default(),
        };
        for (i, at) in to.iter().enumerate().skip(1) {
            if let Some(at) = *at {
                table.entries[i] = at;
                table.index.insert(at, ScopeId::from_index(i));
            }
        }
        table
    }

    /// How many scopes the table holds, the document's included.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the table holds no scope (never: it starts with the document's).
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// An estimate of the table's heap use, in bytes.
    pub fn heap_bytes(&self) -> usize {
        self.entries.capacity() * 12 + self.index.capacity() * 16
    }
}

impl std::ops::Index<ScopeId> for ScopeTable {
    type Output = (ScopeId, NodeId, u32);
    fn index(&self, s: ScopeId) -> &Self::Output {
        &self.entries[s.index()]
    }
}

/// What one build made of the document's shape: its repeats and its
/// essential cells' keys and defaults.
#[derive(Debug, Clone, Default)]
pub struct Structure {
    /// Per essential cell, in cell order: its essential key as (scope,
    /// template slot). The template slot identifies the element and prop
    /// within the scope's template.
    pub essential_slots: Vec<(ScopeId, TemplateSlot)>,
    /// Per essential cell, in cell order: its element's key and the slot's
    /// position among the element's, by which saved state names it.
    pub essential_keys: Vec<(ElemKey, u32)>,
    /// Per essential cell, in cell order: the value the build gives it when
    /// nothing was carried over; saved state holds only the cells that differ.
    pub essential_defaults: Vec<f64>,
    /// Every repeat it expanded.
    pub repeats: Vec<Repeat>,
    /// Every case a collect gathers through.
    pub gates: Vec<Gate>,
    /// Every list of a live length a collect gathers from.
    pub lengths: Vec<Length>,
    /// Every option's weight that its scope decides.
    pub weights: Vec<Weight>,
    /// Every indexed reference a collect gathers whose index a value gives.
    pub indexed: Vec<Indexed>,
    /// Every reference site it built.
    pub sites: Vec<SiteComp>,
    /// Each seeded cell of a copy with state (ADR 0056), in component
    /// order: its component, the cell and the cell it takes its value
    /// from, which a copy first shown after it was built takes again.
    pub copy_seeds: Vec<(
        crate::document::CompIdx,
        crate::document::CellIdx,
        crate::document::CellIdx,
    )>,
    /// Each copy's cell this build seeded, with the cell it took its value
    /// from: once computed, the build gives each its source's value again,
    /// which a computed source has only then (ADR 0056, decision 4).
    pub late_seeds: Vec<(crate::document::CellIdx, crate::document::CellIdx)>,
    /// Each component that reads the first items of a collection
    /// (`ElemPlan::capped`), by the cell of the collection's count, with
    /// how many it reads.
    pub capped: Vec<(crate::document::CellIdx, crate::CompIdx, u32)>,
    /// Per value slot this build's own walk finds writable, in slot order:
    /// its essential key, whatever the record says.
    #[cfg(feature = "slot-records")]
    pub walked_essential_slots: Vec<(ScopeId, TemplateSlot)>,
    /// What each live template slot's own source makes it in this build,
    /// by its (scope, template, template slot).
    #[cfg(feature = "slot-records")]
    pub slot_classes: Vec<((ScopeId, u32, TemplateSlot), SlotClass)>,
    /// What each template slot's cell holds in this build, by its (scope,
    /// template, template slot).
    #[cfg(feature = "slot-records")]
    pub slot_types: Vec<((ScopeId, u32, TemplateSlot), crate::program::ValueType)>,
}

/// What a template slot's cell is in one build.
#[cfg(feature = "testing")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SlotClass {
    /// An essential cell: a stored value that requests set and builds carry over.
    Essential,
    /// A constant, with its value, and whether the compile's record makes
    /// it a document constant.
    Constant {
        /// The constant's value.
        value: f64,
        /// Whether the compile's record makes it a document constant.
        document: bool,
        /// Whether the check's attribute marks its port a constant
        /// ([`PortAttrs::CONSTANT`](crate::compile::ir::PortAttrs::CONSTANT), ADR 0037), which every constant a build
        /// makes, a fold included, must be.
        marked: bool,
    },
    /// A derived cell, computed by an operator over other cells.
    Derived,
    /// Another slot's cell.
    Alias,
}
