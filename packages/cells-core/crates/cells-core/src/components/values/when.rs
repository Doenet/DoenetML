//! `<when>`: its definition and its planner.

use crate::components::define::*;

component! {
    /// `<when>` inside an `<award>`: `value` is 1 while its condition holds
    /// of the values it names, and `fractionSatisfied` how much of it does
    /// (with `matchPartial`, a fraction; else 0 or 1). `met` is how much the
    /// answer's submitted responses did, what its award's credit is a
    /// fraction of. Planned with its answer. One no award holds is a boolean, its condition read from
    /// the values it names as they are; a bare reference to it is that
    /// boolean (ANSWERS-1.3).
    tags: ["when"],
    flags: [owned, copyable],
    renders: Never,
    roles: [When],
    value: Boolean,
    default_prop: value,
    props {
        value: by_planner,
        fractionSatisfied: by_planner,
        // How much of it the submitted responses met: what its award earns.
        met: by_planner { private },
        // Attributes read back as the current core shows them (ADR 0124).
        symbolicEquality: echo("false"),
        expandOnCompare: echo("false"),
        simplifyOnCompare: echo_choice(crate::components::values::math::SIMPLIFY),
        unorderedCompare: echo("false"),
        matchByExactPositions: echo("false"),
        allowedErrorInNumbers: echo("1e-12"),
        includeErrorInNumberExponents: echo("false"),
        allowedErrorIsAbsolute: echo("false"),
        numSignErrorsMatched: echo("0"),
        numPeriodicSetMatchesRequired: echo("3"),
        caseInsensitiveMatch: echo("false"),
        matchBlanks: echo("false"),
        matchPartial: echo("false"),
    }
    // The current core's name of whether its condition holds, its value
    // (`When.js`: `fractionSatisfied === 1`).
    alternate_names {
        conditionSatisfied: value,
    }
    owner: Award,
}
