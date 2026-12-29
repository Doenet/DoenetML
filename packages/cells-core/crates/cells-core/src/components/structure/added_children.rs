//! `_addedChildren`: the children a `<callAction actionName="addChildren">`
//! adds to its target (ADR 0138), and its planner.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::program::OpSpec;

component! {
    /// The children the adders (each a `<callAction
    /// actionName="addChildren">`) of a target add to it, its last child,
    /// made by outlining (ADR 0138): a repeat with an iteration for each
    /// addition, in the order they were made. With one adder an iteration
    /// is its children; with several, `addedLog` records which adder each
    /// addition was, a digit each in base `addedBase`, the first the
    /// lowest, and an iteration holds a gate for each adder, an
    /// `_addedChildren` that holds its children once where the log names
    /// it there (#5416). Its count and log are the adders' to write (an
    /// `addChildren`, and a `deleteChildren` of the target), and saved, so
    /// a reload rebuilds the same children.
    tags: ["_addedChildren"],
    flags: [copyable, passes_disabled],
    structure: Repeat { count: numAdded },
    props {
        // How many times it was added, less what was deleted: the
        // structural count, saved.
        numAdded: by_planner { written_by_action },
        // Which adder made each addition, saved: a digit each, the
        // first the lowest (#5416).
        addedLog: by_planner { private, written_by_action, read_by_action },
        // The number of its target's adders, the log's base.
        addedBase: by_planner { private, read_by_action },
    }
    params { ADDED, LOG }
    planner: Plan(plan),
}

/// Its count and log: none until an adder acts, saved. A gate's count is
/// 1 where the log's digit at its iteration's place is its adder's, else
/// 0: `(log mod b^i - log mod b^(i-1)) / b^(i-1)`, exact for a log below
/// 2^53, which an `addChildren` keeps it (#5416).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut wiring = ElemWiring::of(ComponentType::AddedChildren);
    let (base, gate) = ctx.added_part().unwrap_or((1, None));
    let num_added = match gate {
        None => Wire::param(param::ADDED, 0.0),
        Some((digit, log)) => {
            let log = wiring.hidden(Source::reference(log));
            let at = wiring.hidden(Source::Leaf(Leaf::Scope(ScopeConst::IterIndex)));
            let b = wiring.hidden(Source::constant(f64::from(base)));
            let below = wiring.hidden(Source::computed_k(OpSpec::Sub, at, 1.0));
            let unit = wiring.hidden(Source::computed(OpSpec::Pow, vec![b, below]));
            let next = wiring.hidden(Source::computed_k(OpSpec::Mul, unit, f64::from(base)));
            let hi = wiring.hidden(Source::computed(OpSpec::Mod, vec![log, next]));
            let lo = wiring.hidden(Source::computed(OpSpec::Mod, vec![log, unit]));
            let place = wiring.hidden(Source::computed(OpSpec::Sub, vec![hi, lo]));
            let d = wiring.hidden(Source::computed(OpSpec::Div, vec![place, unit]));
            Wire::from(Source::computed_k(OpSpec::Eq, d, f64::from(digit)))
        }
    };
    wiring.set_planned(Planned {
        numAdded: num_added,
        addedLog: Wire::param(param::LOG, 0.0),
        addedBase: Wire::constant(f64::from(base)),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "added_children.spec.rs"]
mod spec;
