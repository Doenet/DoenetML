//! `<collect>`: its definition and its planner.

use crate::components::define::*;

component! {
    /// `<collect>`: its children are copies of the collected components,
    /// and `count` how many (an aggregate). With `maxNumber`, a number or
    /// a value that can change, it gathers at most that many (the first
    /// ones), built again when it changes (#3832); its `hide`,
    /// when written, is each copy's, as the current core passes it to the
    /// copies (`Collect.js`): written `false`, a hidden original's copy is
    /// shown.
    tags: ["collect"],
    structure: Transparent,
    // What its copies hold is scored where it is written, once.
    scored: Skip,
    settle: CollectsByAttr(componentType, from),
    props {
        count: aggregate(Count, Gathered),
        // The list of its copies' values, each its default prop: what a
        // bare reference to it reads where a value is read (ADR 0041
        // decision 5, CORE-REQUESTS 126).
        values: aggregate(Values { first: None }, Gathered) { unnamed, derived },
        // NaN when not written: each copy hidden as its original is.
        hide: by_planner { rendered },
        // NaN when not written: no maximum. An attribute, not a property
        // (LISTS-2.3).
        maxNumber: by_planner { unnamed },
        // How its entries show, over what their sources write and under
        // what is written on an entry (LISTS-1.5, #3851). Attributes, not
        // properties, as a list's are (LISTS-2.3).
        displayDigits: display { unnamed },
        displayDecimals: display { unnamed },
        displaySmallAsZero: display { unnamed },
        padZeros: display { unnamed },
        avoidScientificNotation: display { unnamed },
        displayBlanks: display { unnamed },
    }
    alternate_names {
        // Its count, as a collection's is named (LISTS-2.3, #3003).
        numItems: count,
    }
    presentation { asList }
    machinery: Collect,
}

#[cfg(all(test, feature = "testing"))]
#[path = "collect.spec.rs"]
mod spec;
