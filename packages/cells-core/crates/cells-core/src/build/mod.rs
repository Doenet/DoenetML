//! The build stage: the compile stamped into a document at given iteration
//! counts, reading the session. A build finds no error the compile did not.
//!
//! **Expand** stamps templates into components. Each instance of a template
//! is a *scope*: scope 0 is the document, every iteration of a repeat is a
//! scope whose parent is the scope the repeat sits in. Scopes carry dense
//! tables (element -> component) so a reference plan resolves with array
//! reads. Scope ids are stable for the session, so essential values carry
//! over per (scope, template slot).
//!
//! **Define**: union-find over aliases makes cells, the author's operators
//! are oriented, and every cell is classed. **Emit**: cells are numbered
//! (constants, then essential, then derived) and operators are bound.
//! [`BuildOutput::schedule`] then orders the instructions.
//!
//! A build reads no analysis of its own: what the compile found over the
//! template graph (ADR 0032), each port's attributes, classes its cells,
//! so a slot's class is the same in every build.
//!
//! Its submodules, in reading order:
//!
//! - [`expand`]: the templates stamped into components, scope by scope;
//! - [`slot_cells`]: the cells the slots will make, and what each reads;
//! - [`define`]: aliased slots merged into cells, and every cell classed;
//! - [`orient`]: the author's binary operators oriented for their inverses;
//! - [`writable`]: which value slots a student's action can write;
//! - [`live`]: which slots the document must compute;
//! - [`emit`]: the cells numbered and the operators bound, into the build;
//! - [`structure`]: what a build made of the document's shape;
//! - [`coverage`]: for tests, whether the template graph covers a build's;

use crate::fx::{HashMap, HashSet};
use std::sync::Arc;

use crate::sym::{Engine, Handle, Tree};

use crate::compile::Failure;
use crate::compile::ir::expr::{Arena, Expr, ExprId, Func, Lowered};
use crate::compile::ir::*;
use crate::compile::keys::pick_position;
use crate::components::{ComponentType, Role};
use crate::dast::{NodeId, StrId, StringTable};

use crate::document::{ChildEntry, ComponentTable, Document, NONE};
use crate::error::{Error, Result};
use crate::index::{CellIdx, CompIdx};
use crate::limits::byte;
use crate::program::VecOp;
use crate::program::{Instr, OpSpec, Post, SymKind};
use crate::program::{Operands, Program, ValueType};
use crate::session::{Counts, MathStore, Session};

mod chunk_vec;
#[cfg(feature = "testing")]
pub(crate) mod coverage;
mod define;
mod emit;
mod expand;
pub(crate) use expand::capped_list_type;
mod live;
mod orient;
mod slot_cells;
mod structure;
mod writable;

use define::Defined;
use emit::Emit;
use slot_cells::SlotCells;
#[cfg(feature = "testing")]
pub use structure::SlotClass;
pub use structure::{
    Gate, Indexed, Length, Repeat, ScopeId, ScopeTable, Structure, TemplateSlot, Weight,
};

crate::index::index_type! {
    /// A build's slot: one prop of one stamped element, before emit gives it
    /// a cell (slots that alias share one). A position in the build's
    /// `sources`.
    pub(crate) struct SlotId;
}

impl crate::sym::Leaf for SlotId {
    fn raw(self) -> u32 {
        self.get()
    }
    fn from_raw(raw: u32) -> Self {
        Self::new(raw)
    }
}

use expand::*;

/// What can go wrong in a build: that it would be larger than the core
/// builds, at counts the compile could not bound, or that the compile
/// missed something, a core bug. Never another author's error.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BuildError {
    /// The structure at these counts is over the size budget
    /// ([`Error::TooLarge`]), found at the element given.
    #[error("{0}")]
    TooLarge(String, Option<NodeId>),
    /// Something the compile's check passed failed: an element, the one
    /// given, or the schedule, which found a cycle.
    #[error(
        "a build after the load found an error the load did not report, which the core must never let happen: {0}"
    )]
    Unchecked(String, Option<NodeId>),
}

impl From<BuildError> for Error {
    fn from(e: BuildError) -> Error {
        match e {
            BuildError::TooLarge(s, _) => Error::TooLarge(s),
            BuildError::Unchecked(s, _) => Error::Unchecked(s),
        }
    }
}

/// A build: the compile stamped with each repeat at its count in `counts`,
/// reading the session. It finds no error the compile did not. With
/// `reseed`, seeded cells take their seeds again whatever the session
/// carries: a later pass of a load.
pub fn build(
    compiled: &Compiled,
    session: &Session,
    math: &mut MathStore,
    counts: &Counts,
    reseed: bool,
) -> std::result::Result<BuildOutput, BuildError> {
    let b = Builder::new(compiled.view(), session, reseed, math, counts);
    let built = (|| {
        let mut x = b.stage()?;
        let slot_cells = crate::trace::span("define").run(|| SlotCells::define(&mut x))?;
        let defined = Defined::by_attributes(&x, slot_cells);
        let _s = crate::trace::span("emit");
        let u = Emit { x }.emit(defined)?;
        crate::trace::count("cells", u.cells.len());
        crate::trace::count("instructions", u.instrs.len());
        crate::trace::count("components", u.components.len());
        Ok(u)
    })();
    built.map_err(|f: Failure| match f.error {
        Error::TooLarge(s) => BuildError::TooLarge(s, f.node),
        e => BuildError::Unchecked(e.to_string(), f.node),
    })
}

/// Which slot defines each cell and which component owns each slot: what
/// a cell's human-readable owner is read from, with the build's own
/// components and strings.
struct CellOwners {
    /// The component and port of the slot defining each cell: `NONE` with
    /// port 0 for a pooled constant, with port 1 for an anonymous slot.
    cell_port: Vec<(CompIdx, u32)>,
}

impl CellOwners {
    /// The owner of `cell`, e.g. "p1.x".
    fn label(&self, cell: CellIdx, components: &ComponentTable, strings: &StringTable) -> String {
        let (comp, pi) = self.cell_port[cell.index()];
        if comp == CompIdx::NONE {
            return match pi {
                0 => "(a pooled constant)",
                _ => "(anonymous cell)",
            }
            .to_string();
        }
        let pi = pi as usize;
        let component_type = components.component_type[comp.index()];
        let owner = match components.name[comp.index()] {
            StrId::NONE => format!("<{}>#{}", component_type.tag(), comp),
            s => strings.get(s).trim().to_string(),
        };
        let n_public = components.comp_cells(comp).len();
        match components.shape(comp).prop_name(n_public, pi) {
            Some(name) => format!("{owner}.{name}"),
            None => format!("{owner}.(hidden slot {pi})"),
        }
    }
}

/// A built document whose program has not yet been scheduled.
pub struct BuildOutput {
    cells: Vec<f64>,
    n_essential: usize,
    n_const: usize,
    instrs: Vec<Instr>,
    components: ComponentTable,
    strings: StringTable,
    root: CompIdx,
    structure: Structure,
    /// The session after this build: its scopes, what is still parked.
    session: Session,
    operands: Operands,
    value_types: Vec<ValueType>,
    tapes: Vec<crate::sym::formula::Curve>,
    /// The words `StyleText` instructions pick among (ADR 0126).
    style_texts: Vec<crate::style::describe::StyleTexts>,
    /// The cells a `fixed` holds.
    holds: crate::program::Holds,
    /// What a cell's owner is read from, for a cycle's error.
    owners: CellOwners,
    /// Where values read each other in a circle that is no instruction's
    /// (`Expanded::cycle`).
    cycle: Option<String>,
    /// Which cells the document computes.
    live: Live,
    /// The exact number of each cell that has one (ADR 0141).
    exact: crate::fx::FxMap<CellIdx, crate::program::Exact>,
    /// `SymState::decimal`.
    decimal: crate::fx::HashSet<CellIdx>,
    /// `SymState::simplified`.
    simplified: crate::fx::HashSet<CellIdx>,
}

/// Which cells a build computes: a bit per cell, set for one some output
/// or the core itself reads.
#[derive(Debug, Clone, Default)]
pub(crate) struct Live {
    pub(crate) cells: Vec<u64>,
    /// The same by this build's own walk, whatever the record says.
    #[cfg(feature = "slot-records")]
    pub(crate) walked: Vec<u64>,
}

impl BuildOutput {
    /// Schedule the program into a document of `compiled` that owns
    /// `math`, the math this build was lent.
    pub fn schedule(
        self,
        compiled: Arc<Compiled>,
        math: MathStore,
    ) -> std::result::Result<Document, BuildError> {
        let (built, session) = self.schedule_built(&math)?;
        Ok(Document::new(
            built,
            session,
            math,
            crate::document::Loaded::of(compiled),
        ))
    }

    /// Schedule the program: what the build made, as a document holds it,
    /// and the session the build returned. For a caller that keeps the
    /// math it lent the build itself, rather than in a document, given here.
    pub fn schedule_built(
        self,
        math: &MathStore,
    ) -> std::result::Result<(crate::document::Built, Session), BuildError> {
        let (built, session, cycle) = self.schedule_pass(math);
        match cycle {
            Some(cycle) => Err(cycle),
            None => Ok((built, session)),
        }
    }

    /// [`Self::schedule_built`] for a pass that may not be the last: with
    /// the error of values that read each other in a circle, each missing.
    /// While a repeat has not its iterations yet, or a case is not shown
    /// yet, a collect's first item can be one that reads the first item,
    /// which it is not once they are there: no error, unless the
    /// structure is settled.
    pub(crate) fn schedule_pass(
        mut self,
        math: &MathStore,
    ) -> (crate::document::Built, Session, Option<BuildError>) {
        let n = self.cells.len();
        let (mut program, stuck) = Program::schedule(self.instrs, n, self.operands);
        program.tapes = self.tapes;
        program.style_texts = self.style_texts;
        program.holds = self.holds;
        blank(&stuck, &mut self.cells);
        let owner = self.cycle.or_else(|| {
            let cell = stuck.first()?.out;
            Some(self.owners.label(cell, &self.components, &self.strings))
        });
        let cycle = owner.map(|owner| BuildError::Unchecked(Error::Cycle(owner).to_string(), None));
        let mut built = crate::document::Built::new(
            self.cells,
            self.n_essential,
            self.n_const,
            self.value_types,
            program,
            self.components,
            self.strings,
            self.root,
            self.structure,
            &self.session,
            self.live,
            &math.engine,
        );
        built.sym.exact = self.exact;
        built.sym.decimal = self.decimal;
        built.sym.simplified = self.simplified;
        (built, self.session, cycle)
    }
}

/// Make each output of `stuck`, instructions on a cycle, missing.
fn blank(stuck: &[Instr], cells: &mut [f64]) {
    for ins in stuck {
        let out = ins.out.index();
        cells[out..out + ins.op.n_out()].fill(crate::program::MISSING);
    }
}
