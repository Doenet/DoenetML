//! A tick at run time: requests are snapped for sticky groups, inverted down
//! to essential cells, and the derived cells downstream recomputed. A tick
//! only reads the scheduled [`Program`](crate::program::Program) and writes
//! cells.

// The boundary of ADR 0114: a tick takes what a renderer and a student
// pass, so nothing in it may panic on input.
#![warn(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]

use crate::index::CellIdx;

pub(crate) mod eval;
pub mod invert;
pub(crate) mod rigid;
pub(crate) mod snap;

/// A renderer's ask to change one cell to a value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Request {
    /// The cell to change.
    pub cell: CellIdx,
    /// The value asked for.
    pub value: f64,
}

/// What one tick changed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TickOutcome {
    /// Cells whose value changed, essential ones first in request order,
    /// then derived ones in schedule order. No duplicates within each part.
    pub changed: Vec<CellIdx>,
    /// Requests that were dropped because an inverse was undefined or the
    /// request landed on a constant.
    pub dropped: Vec<Request>,
    /// The tick changed a structural cell and the document was rebuilt:
    /// cell indices and the component table are new, `changed` is empty.
    pub rebuilt: bool,
    /// The rebuild failed: the tick's writes were undone, so the document
    /// is as it was before the tick, `changed` is empty and `dropped`
    /// holds every request of the tick.
    pub rebuild_error: Option<String>,
    /// The failed rebuild, when the core failed (`cells-unchecked`, a core
    /// bug) rather than refused it: the document is as it was (#3042). A
    /// rebuild past the size budget is a refusal instead.
    pub failure: Option<Failure>,
    /// How many build passes the rebuild took to settle; 0 without one.
    pub rebuild_passes: u32,
    /// How many follow-up ticks it ran: a button pressed because a
    /// condition rose or what it waits on acted (ADR 0042), each its own
    /// tick, folded into this outcome.
    pub follow_ups: u32,
    /// What the tick refused, said to its caller in this outcome alone and
    /// never kept on the document: a call is no diagnostic (ADR 0013, step
    /// D). An `<updateValue>` whose write its target can't take
    /// (`doenet-w0223`, ACTIONS-1.4), an action its target doesn't allow
    /// now (`cells-action-refused`), a change past the size budget
    /// (`cells-too-large`, #3042).
    pub refusals: Vec<Refusal>,
}

impl TickOutcome {
    /// The refusal of a change whose rebuild asked for more than the core
    /// builds (#3042), if the tick refused one.
    pub fn refused_rebuild(&self) -> Option<&Refusal> {
        self.refusals
            .iter()
            .find(|r| r.reason == RefusalReason::TooLarge)
    }
}

/// Why a tick refused what it was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RefusalReason {
    /// A write its target can't take: nothing changed.
    ChangedNothing,
    /// An action its target doesn't allow now (`only_if`).
    NotAllowedNow,
    /// A change that asked for more than the core builds.
    TooLarge,
}

/// A request or an action a tick refused (step D): what a caller is told
/// once, in the outcome of the call that asked.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Refusal {
    /// The component refused: the action's, or the input whose change was
    /// refused. None when there is no such component.
    pub component: Option<crate::CompIdx>,
    /// The DAST node of that component, to place a message by.
    pub node: Option<crate::dast::NodeId>,
    /// Why.
    pub reason: RefusalReason,
    /// The stable name of the situation, as a diagnostic's.
    pub code: &'static str,
    /// It as an English sentence.
    pub message: String,
    /// The values that fill the coded message's blanks.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub args: std::collections::BTreeMap<&'static str, crate::DiagnosticArg>,
}

/// A failure of the core in a call: the call is not done (`ok: false`),
/// and the document is as it was.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Failure {
    /// The stable name of the failure.
    pub code: &'static str,
    /// It as an English sentence.
    pub message: String,
    /// The DAST node it is at, when there is one.
    pub node: Option<crate::dast::NodeId>,
}
