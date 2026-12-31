//! `_caseCondition`: what a `<case>` tells about its condition.

use crate::components::define::*;

component! {
    /// What `$c.conditionSatisfied` of a `<case name="c">` reads: whether the
    /// case's condition holds now, shown or not
    /// (conditionalContent.case-condition-satisfied). A case is a branch its
    /// conditional makes, no component (REFERENCES-1.9), so outlining makes
    /// this beside the conditional, by the case's name, where something reads
    /// it. Planned as the conditional's own conditions are.
    tags: ["_caseCondition"],
    flags: [internal, not_extendable],
    renders: Never,
    roles: [CaseCondition],
    props {
        conditionSatisfied: by_planner,
    }
    machinery: CaseCondition,
}

#[cfg(all(test, feature = "testing"))]
#[path = "case_condition.spec.rs"]
mod spec;
