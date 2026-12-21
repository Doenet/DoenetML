//! `<award>`: its definition and its planner.

use crate::components::define::*;

component! {
    /// `<award credit="0.5">` inside an `<answer>`: `fractionSatisfied` is
    /// how far its `<when>` holds (1 or 0, a fraction with `matchPartial`;
    /// whether its content equals the submitted response), and `awarded`
    /// is `credit` times that. Planned with its answer.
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
        awarded: computed(OpSpec::Mul, [credit, fractionSatisfied]),
        // What it earned at the last submission, a number, whether or not
        // the answer used it (#3761).
        creditAchieved: computed(OpSpec::Mul, [credit, fractionSatisfied]),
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
/// The position of `awarded`: `credit` when the award holds, else 0.
pub const AWARDED: usize = Props::AT.awarded;
