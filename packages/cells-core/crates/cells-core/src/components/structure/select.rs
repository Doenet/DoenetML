//! `<select>`: its definition and its planner.

use crate::components::define::*;

component! {
    /// `<select>`, a load-time choice: its children are the content of the
    /// options it picked, flattened like a repeat's iterations.
    tags: ["select"],
    flags: [not_extendable, passes_disabled],
    structure: Transparent,
    props {
        hide: by_planner { rendered },
        // How many options it picks (LISTS-2.3).
        numItems: by_planner,
    }
    presentation { asList }
    machinery: Choice,
}

#[cfg(all(test, feature = "testing"))]
#[path = "select.spec.rs"]
mod spec;
