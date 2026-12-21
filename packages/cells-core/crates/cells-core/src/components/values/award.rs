//! `<award>`: its definition and its planner.

use crate::components::define::*;

component! {
    /// `<award credit="0.5">` inside an `<answer>`: `fractionSatisfied` is
    /// how far its `<when>` holds (1 or 0, a fraction with `matchPartial`;
    /// whether its content equals the submitted response),
    /// `creditAchieved` is `credit` times that, and `awarded` whether the
    /// last submission used it (`answer.awards-credited`). Planned with
    /// its answer.
    tags: ["award"],
    flags: [owned],
    renders: Never,
    // A bare reference is whether it was awarded (REFERENCES-1.3).
    reads_as: Boolean,
    roles: [Award],
    default_prop: awarded,
    props {
        credit: attr(1.0),
        fractionSatisfied: by_planner,
        creditAchieved: computed(OpSpec::Mul, [credit, fractionSatisfied]),
        awarded: by_planner,
        // Its feedback (the structure-pages group): its `feedbackText`
        // as written; how many feedbacks it shows, those its
        // `feedbackCodes` name in the `<feedbackDefinition>`s around it
        // and its `feedbackText`, while it is awarded, else none; and the
        // first of them, else the empty text.
        feedbackText: by_planner,
        numFeedbacks: by_planner,
        feedback: by_planner,
        // Every feedback it shows, joined by a space.
        feedbacks: by_planner,
    }
    owner: Answer,
}

/// The position of `credit`: what the award gives when it holds.
pub const CREDIT: usize = Props::AT.credit;
/// The position of `fractionSatisfied`: how far the award holds.
pub const FRACTION_SATISFIED: usize = Props::AT.fractionSatisfied;
/// The position of `awarded`: whether the last submission used the award.
pub const AWARDED: usize = Props::AT.awarded;
