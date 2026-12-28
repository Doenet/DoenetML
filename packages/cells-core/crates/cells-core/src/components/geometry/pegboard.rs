//! `<pegboard>`: a lattice of pegs drawn over the whole of its graph,
//! `dx` by `dy` from (`xOffset`, `yOffset`), as the current core's
//! `Pegboard.js`. Its values are its attributes, read by the renderer and
//! by a reference (`$pb.xOffset`).

use crate::components::define::*;

component! {
    /// `<pegboard dx="1" dy="1" xOffset="0" yOffset="0"/>`: pegs at every
    /// `(xOffset + i dx, yOffset + j dy)` the graph shows.
    tags: ["pegboard"],
    flags: [copyable],
    renders: InGraph,
    props {
        dx: attr(1.0) { rendered },
        dy: attr(1.0) { rendered },
        xOffset: attr(0.0) { rendered },
        yOffset: attr(0.0) { rendered },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
    }
    planner: Props,
}

#[cfg(all(test, feature = "testing"))]
#[path = "pegboard.spec.rs"]
mod spec;
