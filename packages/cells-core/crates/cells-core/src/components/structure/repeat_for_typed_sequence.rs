//! `<repeatForSequence type="letters">` and `type="math"`: a repeat over a
//! sequence of letters or math, its values counted when compiled from its
//! literal parameters, as a `<sequence>` of that type counts them (ADR
//! 0074). Its iterations are a static list, as a `<repeat>`'s over a
//! literal `for` are; the value `valueName` names is a text or a math.

use crate::components::define::*;

component! {
    /// A `<repeatForSequence>` whose `type` is `letters` or `math`: one
    /// iteration per value of the sequence its `from`, `to`, `step`,
    /// `length` and `exclude` give, read as letters or math, never as
    /// numbers (`from="f"`, `from="x" step="h"`). Its `count` is a
    /// constant; the item is the value at its iteration's place.
    tags: ["repeatForSequence"],
    flags: [internal, rebuilt_on_copy, passes_disabled],
    structure: Repeat { count: count },
    props {
        count: by_planner,
        // How many iterations it makes, as the current core names it.
        numItems: computed(OpSpec::Copy, [count]),
        // 1 when `hide` hides it and what it holds (a literal `hide`).
        hide: by_planner { rendered },
    }
    presentation { asList }
    // Read where its values are counted, and by a copy whose own make it
    // one whose count follows a value (`structural_sequence`).
    attributes {
        from: Scalar,
        to: Scalar,
        step: Scalar,
        length: Scalar,
        exclude: Entries,
        r#type: Text,
        hide: Flag(false),
    }
    machinery: RepeatFor,
}
