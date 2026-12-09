//! `<collect>`: its definition and its planner.

use crate::components::define::*;

component! {
    /// `<collect>`: its children are copies of the collected components,
    /// and `count` how many (an aggregate). With `maxNumber`, a literal
    /// number, it gathers at most that many (the first ones); its `hide`,
    /// when written, is each copy's, as the current core passes it to the
    /// copies (`Collect.js`): written `false`, a hidden original's copy is
    /// shown.
    tags: ["collect"],
    structure: Transparent,
    settle: CollectsByAttr(componentType, from),
    props {
        count: aggregate(Count, Gathered),
        // NaN when not written: each copy hidden as its original is.
        hide: by_planner { rendered },
        // NaN when not written: no maximum.
        maxNumber: by_planner,
    }
    presentation { asList }
    machinery: Collect,
}

/// The position of `count`: how many components it collects.
pub const COUNT: usize = Props::AT.count;

#[cfg(all(test, feature = "testing"))]
#[path = "collect.spec.rs"]
mod spec;
