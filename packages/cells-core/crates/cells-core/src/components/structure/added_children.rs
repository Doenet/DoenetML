//! `_addedChildren`: the children a `<callAction actionName="addChildren">`
//! adds to its target (ADR 0138), and its planner.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// The children an adder (a `<callAction actionName="addChildren">`)
    /// adds to its target, its target's last child, made by outlining
    /// (ADR 0138): a repeat whose iteration is the adder's children, as
    /// many times as it acted. Its count, `numAdded`, is the adder's to
    /// write (its `addChildren`, and a `deleteChildren` of the target), and
    /// saved, so a reload rebuilds the same children.
    tags: ["_addedChildren"],
    flags: [copyable, passes_disabled],
    structure: Repeat { count: numAdded },
    props {
        // How many times it was added, less what was deleted: the
        // structural count, saved.
        numAdded: by_planner { written_by_action },
    }
    params { ADDED }
    planner: Plan(plan),
}

/// Its count: none until an adder acts, saved.
pub(crate) fn plan(_ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut wiring = ElemWiring::of(ComponentType::AddedChildren);
    wiring.set_planned(Planned {
        numAdded: Wire::param(param::ADDED, 0.0),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "added_children.spec.rs"]
mod spec;
