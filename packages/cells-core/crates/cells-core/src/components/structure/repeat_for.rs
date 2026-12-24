//! `<repeat for>`: its definition and its planner.

use crate::components::define::*;

component! {
    /// `<repeat for="$fi.allIteratesWithInitial" valueName="x" indexName="i">`:
    /// a repeat over a list, one iteration per item; `$x` is the item, a tuple.
    /// Its `count` (the structural cell) aliases the list's length. The lists
    /// it takes are a `<functionIterates>`' `allIteratesWithInitial` and
    /// `iterates`.
    tags: ["repeat"],
    flags: [rebuilt_on_copy, passes_disabled],
    structure: Repeat { count: count },
    props {
        count: by_planner,
        // How many iterations it makes, as the current core names it.
        numItems: by_planner,
        // 1 when `hide` hides it and what it holds (a literal `hide`).
        hide: by_planner { rendered },
        // The list of its iterations' values, each its one component's: what
        // a bare reference to it reads where a value is read (ADR 0041
        // decision 5, #3822).
        values: aggregate(Values { first: None }, Iterations) { unnamed, derived },
        // Where each iteration holds several, the list of their products:
        // what a math reads of a bare reference to it (ADR 0136).
        products: aggregate(Products, Iterations) { unnamed, derived },
    }
    presentation { asList }
    machinery: RepeatFor,
}

#[cfg(all(test, feature = "testing"))]
#[path = "repeat_for.spec.rs"]
mod spec;
