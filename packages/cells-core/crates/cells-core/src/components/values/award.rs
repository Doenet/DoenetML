//! `<award>`: its definition and its planner.

use crate::components::define::*;

component! {
    /// `<award credit="0.5">` inside an `<answer>`: `fractionSatisfied` is
    /// how far its `<when>` holds (1 or 0, a fraction with `matchPartial`;
    /// whether its content equals the submitted response),
    /// `creditAchieved` is `credit` times that, and `awarded` whether the
    /// last submission used it (`answer.awards-credited`), each as the
    /// last submission left it. Planned with its answer.
    tags: ["award"],
    flags: [owned],
    renders: Never,
    // A bare reference is whether it was awarded (REFERENCES-1.3).
    reads_as: Boolean,
    roles: [Award],
    default_prop: awarded,
    props {
        credit: attr(1.0),
        // Its credit as given or written, before it is held from 0 to 1:
        // named, so a write saves and reloads (#3758).
        writtenCredit: by_planner { private },
        // What its last submission left, recorded as its answer's credit
        // is (#3009): each of them its `…IfSubmit`, what a submission now
        // would leave, once the submission's tick settled; nothing changes
        // them until the next (answer.just-submitted, tags/answer.md). Kept
        // as scores are, which the document reads at a submission.
        fractionSatisfied: by_planner { written_by_action },
        creditAchieved: by_planner { written_by_action },
        awarded: by_planner { written_by_action },
        fractionSatisfiedIfSubmit: by_planner { private, score },
        creditAchievedIfSubmit: computed(OpSpec::Mul, [credit, fractionSatisfiedIfSubmit]) { private, score },
        awardedIfSubmit: by_planner { private, score },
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
        // The same, as an index takes one (`$x.feedbacks[2]`):
        // joined by U+001E, planned where the document reads them.
        feedbackEntries: by_planner { text, private },
        // Attributes read back as the current core shows them (ADR 0124).
        matchPartial: echo("false"),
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
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
    }
    // Of several `<when>`s, the last (REFERENCES-1.7).
    read_once { When }
    owner: Answer,
}
