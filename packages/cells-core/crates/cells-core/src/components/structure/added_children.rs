//! `_addedChildren`: the children a `<callAction actionName="addChildren">`
//! adds to its target (ADR 0138), and its planner.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::program::text_ops::SplitBy;
use crate::program::{OpSpec, SymKind, TextMatch};

component! {
    /// The children the adders (each a `<callAction
    /// actionName="addChildren">`) of a target add to it, its last child,
    /// made by outlining (ADR 0138): a repeat with an iteration for each
    /// addition, in the order they were made. With one adder an iteration
    /// is its children; with several, `addedLog` records which adder each
    /// addition was, a character each ([`log_char`]), and an iteration
    /// holds a gate for each adder, an `_addedChildren` that holds its
    /// children once where the log names it there (#5416). The log is a
    /// text, so however many were added each is told from the others
    /// (#6021). Its count and log are the adders' to write (an
    /// `addChildren`, and a `deleteChildren` of the target), and saved, so
    /// a reload rebuilds the same children.
    tags: ["_addedChildren"],
    flags: [copyable, passes_disabled],
    structure: Repeat { count: numAdded },
    props {
        // How many times it was added, less what was deleted: the
        // structural count, saved.
        numAdded: by_planner { written_by_action },
        // Which adder made each addition, saved (#5416, #6021).
        addedLog: by_planner { private, text, written_by_action, read_by_action },
        // Whether it keeps its log: where it has gates.
        logged: by_planner { private, read_by_action },
    }
    params { ADDED, LOG }
    planner: Plan(plan),
}

/// What the log writes for an addition of the adder of `digit`: a character that is no white space.
pub(crate) fn log_char(digit: u32) -> char {
    let at = if digit < 75 { 0x30 } else { 0x4E00 };
    char::from_u32(at + digit).unwrap_or('0')
}

/// Its count and log: none until an adder acts, saved. A gate's count is
/// 1 where the log's character at its iteration's place is its adder's,
/// else 0.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut wiring = ElemWiring::of(ComponentType::AddedChildren);
    let empty = ctx.intern("");
    let (logged, num_added) = match ctx.added_part() {
        // `Children` is said of an iteration, never of an element.
        None | Some(AddedPart::Children { .. }) => (false, Wire::param(param::ADDED, 0.0)),
        Some(AddedPart::Outer { gated, .. }) => (gated, Wire::param(param::ADDED, 0.0)),
        Some(AddedPart::Gate { digit, log }) => {
            let log = wiring.hidden(Source::reference(log));
            let at = wiring.hidden(Source::Leaf(Leaf::Scope(ScopeConst::IterIndex)));
            let by = wiring.hidden(Source::constant(SplitBy::Letter.code()));
            let piece = OpSpec::Sym(SymKind::SplitPiece);
            let made_by = wiring.hidden(Source::computed(piece, vec![log, at, by]));
            let own = ctx.intern(&log_char(digit).to_string());
            let own = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(own))));
            let equals = OpSpec::Sym(SymKind::TextEquals {
                case_insensitive: false,
                matching: TextMatch::Whole,
                blanks: true,
            });
            (false, Wire::computed(equals, vec![made_by, own]))
        }
    };
    wiring.set_planned(Planned {
        numAdded: num_added,
        addedLog: Wire::given_text(GivenId::Param(param::LOG), empty),
        logged: Wire::constant(f64::from(u8::from(logged))),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "added_children.spec.rs"]
mod spec;
