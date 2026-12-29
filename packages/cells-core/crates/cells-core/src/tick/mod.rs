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
    /// The failed rebuild as a diagnostic, for a renderer to show where
    /// the change was refused (#3042): a warning at the input whose
    /// request asked for the structure (the size budget, `cells-too-large`),
    /// or an error when the core failed (`cells-unchecked`, a core bug).
    pub rebuild_failure: Option<crate::Diagnostic>,
    /// Where the failed rebuild's error box goes, in the build the document
    /// kept: at the input instance whose change was refused
    /// ([`crate::Document::rebuild_failure`]'s). None without a failure or
    /// without such an input.
    pub rebuild_failure_box: Option<crate::RebuildBox>,
    /// How many build passes the rebuild took to settle; 0 without one.
    pub rebuild_passes: u32,
    /// How many follow-up ticks it ran: a button pressed because a
    /// condition rose or what it waits on acted (ADR 0042), each its own
    /// tick, folded into this outcome.
    pub follow_ups: u32,
    /// What the tick tells an author about the source as it ran: an
    /// action whose write its target can't take (`doenet-w0223`, ACTIONS-1.4).
    pub warnings: Vec<crate::Diagnostic>,
}
