//! `<functionIterates>`: its definition and its planner.

use crate::components::define::*;
use crate::program::{SymKind, VecOp};

component! {
    /// `<functionIterates function="$f" initialValue="$x0" numIterates="n">`:
    /// `n` applications of `f`, a collection (LISTS-1.3). Built like a
    /// repeat: iteration k holds one hidden tuple, the k-th iterate, `f` of
    /// the initial value when k is 1 and of iteration k-1's tuple
    /// otherwise, lowered to numeric operators. `count` (the structural
    /// cell) is `n`. `iterates` is the list of the iterations' values
    /// ([`Collection::Iterations`](crate::components::Collection::Iterations)), `allIteratesWithInitial` the same with
    /// `initialValue` first, and `finalIterate` the last of those.
    tags: ["functionIterates"],
    flags: [copyable],
    renders: Never,
    // A bare reference reads as its iterates, a math holding their list,
    // as the current core shows it.
    reads_as: MathValue,
    structure: Repeat { count: count },
    default_prop: iterates,
    props {
        // An attribute, not a property (LISTS-2.3).
        numIterates: attr(0.0) { unnamed },
        // A count that isn't whole is rounded, as `Math.round` (#4299).
        numIteratesRounded: computed(OpSpec::Round, [numIterates]) { unnamed },
        numIteratesClamped: computed(OpSpec::Vec(VecOp::Clamp), [numIteratesRounded, (0.0), (10_000.0)]) { unnamed },
        count: computed(OpSpec::NanTo, [numIteratesClamped, (0.0)]),
        // How many iterates it makes, as the current core names it.
        numItems: computed(OpSpec::Copy, [count]),
        // How many entries each iterate has: the function's variables.
        numDimensions: by_planner,
        // The value `f` is first applied to: the one number of a function
        // of one variable, else the tuple of its entries, which follow,
        // unused ones NaN.
        initialValue: by_planner,
        initialEntry1: by_planner,
        initialEntry2: by_planner,
        initialEntry3: by_planner,
        initialEntry4: by_planner,
        initialEntry5: by_planner,
        initialEntry6: by_planner,
        initialEntry7: by_planner,
        initialEntry8: by_planner,
        iterates: by_planner,
        allIteratesWithInitial: by_planner,
        numItemsWithInitial: computed(OpSpec::Add, [count, (1.0)]),
        finalIterate: computed(OpSpec::Sym(SymKind::ListItem), [allIteratesWithInitial, numItemsWithInitial]),
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
    }
    // Its iterates by the current core's other name.
    alternate_names {
        allIterates: iterates,
    }
    attributes {
        // Its iterates are numbers, as they always are here (a function
        // that is no numeric one is refused): accepted (#2866).
        forceNumeric: On,
    }
    machinery: FunctionIterates,
}

/// The count prop of the list a `<functionIterates>`' prop at `position`
/// holds, by position: `numItems` for its `iterates` (its default prop,
/// `None`), `numItemsWithInitial` for its `allIteratesWithInitial`; None
/// for any other prop or type. A list of these whose count is a cell is a
/// capped list's collection (ADR 0129, amended; CORE-REQUESTS row 176).
pub(crate) fn iterates_count(
    ty: crate::components::ComponentType,
    position: Option<usize>,
) -> Option<usize> {
    if ty.def().machinery != Some(crate::components::Machinery::FunctionIterates) {
        return None;
    }
    let at = Props::AT;
    match position {
        None => Some(at.numItems),
        Some(p) if p == at.iterates => Some(at.numItems),
        Some(p) if p == at.allIteratesWithInitial => Some(at.numItemsWithInitial),
        _ => None,
    }
}

/// Whether `numIterates` is written as a number: the iterates are then
/// spliced as that many entries where listed, not a live collection.
pub(crate) fn count_written(text: Option<&str>) -> bool {
    text.is_some_and(|t| t.trim().parse::<f64>().is_ok())
}

// One initial entry for each of the `MAX_TUPLE` an iterate holds.
const _: () = assert!(
    Props::AT.initialEntry8 - Props::AT.initialEntry1 + 1 == crate::components::MAX_TUPLE,
    "an initial entry per entry of a tuple"
);

#[cfg(all(test, feature = "testing"))]
#[path = "function_iterates.spec.rs"]
mod spec;
