//! `<answer>`: its definition and its planner.

use crate::compile::api::*;
use crate::components::define::*;
use crate::document::ActionView;
use crate::tick::Request;

component! {
    /// `<answer>`: `submitted` is an essential math cell that a submit request
    /// sets to the response; `credit` compares it with `correct`
    /// (`symbolicEquality`: as written), or, with `<award>` children, is the
    /// most any award gives. `numSubmissions` counts submits.
    ///
    /// The response of a `<choiceInput selectMultiple>` is a list, the
    /// places it chose in the order chosen (ADR 0077, amended): two named
    /// sequences, one cell a choice, `responseIndices` the input's
    /// `selectedIndices` and `submittedIndices` the essential copy a
    /// submit takes, each the missing value past its length. `response`
    /// and `submitted` are then their first entries. Every other answer's
    /// are empty.
    tags: ["answer"],
    flags: [copyable, symbolic],
    list_item: Answer,
    scored: Item(credit, weight, justSubmitted, handGraded, responded),
    submit: Copies(response, submitted, responseIndices, submittedIndices),
    default_prop: submitted,
    sequence: [responseIndices, submittedIndices]
        quiet [responseIndices, submittedIndices]
        written [submittedIndices],
    props {
        response: attr(NO_VALUE) { ref_prop: expr, read_by_action, expr_when: submitted },
        correct: children { expr_when: submitted },
        // A submit writes these (`Document::submit`).
        submitted: attr(NO_VALUE) { written_by_action, expr_when: submitted },
        credit: by_planner { rendered, score },
        weight: attr(1.0),
        numSubmissions: attr(0.0) { written_by_action, rendered },
        // Section-wide check work (ADR 0097): whether it was just
        // submitted, which its submit sets and a change of what its credit
        // depends on clears (`Document::clear_just_submitted`); how many
        // submits it has left, its
        // own `maxNumAttempts`'s or, under a section-wide check work, the
        // container's; and whether its check work is its input's or that
        // container's.
        justSubmitted: by_planner { written_by_action, rendered, read_by_action, boolean },
        maxNumAttempts: attr(f64::INFINITY),
        numAttemptsLeft: by_planner { rendered, read_by_action },
        disabled: computed(OpSpec::Lt, [numAttemptsLeft, (1.0)]) { rendered, boolean },
        delegateCheckWorkToAncestor: by_planner { rendered, boolean },
        delegateCheckWorkToInput: by_planner { rendered, boolean },
        delegateCheckWork: computed(OpSpec::Max, [delegateCheckWorkToAncestor, delegateCheckWorkToInput]) { rendered, boolean },
        // A hand-graded answer (ADR 0098): a literal 0/1, its credit 0,
        // and what a cascade reads of it as its progress, `responded`: 1
        // once the response it last submitted is not blank.
        handGraded: by_planner { boolean },
        responded: by_planner { boolean },
        // Whether it was ever submitted (the current core's
        // `responseHasBeenSubmitted`).
        responseHasBeenSubmitted: by_planner { boolean },
        // Whether it colors each input by the awards reading it (a literal
        // 0/1, ADR 0077): each input's credit is then its response's
        // `creditAchieved`, where its awards give one.
        colorInputsSeparately: by_planner { boolean },
        // Its awards' feedbacks (the structure-pages group): how many
        // they show, and the first.
        numFeedbacks: by_planner,
        feedback: by_planner,
        // Attributes read back as the current core shows them (ADR 0124).
        matchPartial: echo("false"),
        disableAfterCorrect: echo("false"),
        displayDigitsForResponses: echo("10"),
        displayDigitsForCreditAchieved: echo("3"),
        inline: echo("false"),
        symbolicEquality: echo("false"),
        forceFullCheckWorkButton: echo("false"),
        forceSmallCheckWorkButton: echo("false"),
        simplifyOnCompare: echo_choice(&["none", "full", "numbers", "numberspreserveorder=numbersPreserveOrder", "normalizeorder=normalizeOrder", "true=full", "false=none", "=full"]),
        expandOnCompare: echo("false"),
        unorderedCompare: echo("false"),
        matchByExactPositions: echo("false"),
        numAwardsCredited: echo("1"),
        allowedErrorInNumbers: echo("0"),
        includeErrorInNumberExponents: echo("false"),
        allowedErrorIsAbsolute: echo("false"),
        numSignErrorsMatched: echo("0"),
        numPeriodicSetMatchesRequired: echo("3"),
        caseInsensitiveMatch: echo("false"),
        matchBlanks: echo("false"),
        selectMultiple: echo("false"),
        shuffleOrder: echo("false"),
        preserveLastChoice: echo("false"),
        disableWrongChoices: echo("false"),
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
        expanded: echo("false"),
        showPreview: echo("false"),
        labelIsName: echo("false"),
    }
    alternate_names {
        // The current core's name for `credit`, so `$ans.creditAchieved`
        // resolves.
        creditAchieved: credit,
    }
    // Whether its inputs show and color correctness, which a renderer
    // reads from the answer (ADR 0094: inputs it reads by `forAnswer` too).
    // How it shows its correctness and its check-work button, which a
    // renderer reads (the current core's answer attributes).
    presentation {
        showCorrectness,
        colorCorrectness,
        colorInputsSeparately,
        submitLabel,
        submitLabelNoCorrectness,
        forceFullCheckWorkButton,
        forceSmallCheckWorkButton
    }
    actions { submitAnswer: submit }
    machinery: Answer,
}

/// `submitAnswer`: copies its own response (with its list, entry by entry),
/// then each response child's (their `submit`), into the submitted cells,
/// and counts the submission; nothing once it has no attempt left (ADR
/// 0097).
fn submit(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    if view.value(at.numAttemptsLeft) < 1.0 {
        return Vec::new();
    }
    let mut requests = vec![view.request(at.submitted, view.value(at.response))];
    requests.extend(view.copy_sequence(RESPONSE_INDICES, SUBMITTED_INDICES));
    for child in view.children() {
        requests.extend(view.act(child, "submit"));
    }
    // Its responses in the iterations of a `<repeat>` in it (ANSWERS-1.2).
    for r in view.responses_below() {
        requests.extend(view.act(r, "submit"));
    }
    requests.push(view.request(at.numSubmissions, view.value(at.numSubmissions) + 1.0));
    requests.push(view.request(at.justSubmitted, 1.0));
    requests
}

/// The named sequence of a list response's live entries (ADR 0077,
/// amended).
const RESPONSE_INDICES: usize = 0;
/// The named sequence of a list response's submitted entries.
const SUBMITTED_INDICES: usize = 1;

/// The position of `response`: the live response a submit takes.
pub const RESPONSE: usize = Props::AT.response;
/// The position of `correct`: what the response is compared with.
pub const CORRECT: usize = Props::AT.correct;
/// The position of `submitted`: the response as last submitted.
pub const SUBMITTED: usize = Props::AT.submitted;
/// The position of `credit`: the credit the submitted response earns.
pub const CREDIT: usize = Props::AT.credit;
/// The position of `weight`: how much its credit counts in an aggregate.
pub const WEIGHT: usize = Props::AT.weight;
/// The position of `numSubmissions`: how many submits there have been.
pub const NUM_SUBMISSIONS: usize = Props::AT.numSubmissions;
/// The position of `justSubmitted`: 1 from its submit until a change of
/// what its credit depends on (ADR 0097).
pub const JUST_SUBMITTED: usize = Props::AT.justSubmitted;

#[cfg(all(test, feature = "testing"))]
#[path = "answer.spec.rs"]
mod spec;
