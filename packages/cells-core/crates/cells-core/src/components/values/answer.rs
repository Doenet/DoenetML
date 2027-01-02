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
    /// submit takes, each the missing value past its length;
    /// `responseTexts` and `submittedTexts` the texts of the choices at
    /// those places, which `$a.submittedResponse[k]` reads (#4551). `response`
    /// and `submitted` are then their first entries. Every other answer's
    /// are empty.
    tags: ["answer"],
    flags: [copyable, symbolic, worked],
    list_item: Answer,
    scored: Item(credit, weight, justSubmitted, handGraded, responded),
    submit: Copies(response, submitted, responseIndices, submittedIndices),
    default_prop: submitted,
    sequence: [responseIndices, submittedIndices, responseTexts, submittedTexts]
        quiet [responseIndices, submittedIndices, responseTexts, submittedTexts]
        written [submittedIndices],
    props {
        response: attr(NO_VALUE) { ref_prop: expr, read_by_action, expr_when: submitted },
        correct: children { expr_when: submitted },
        // A submit writes these (`Document::submit`).
        submitted: attr(NO_VALUE) { written_by_action, expr_when: submitted },
        // Its credit, recorded at each submission (#3009): what
        // `creditLive` was once the submission's tick settled, which a
        // tick after it writes (`Document::store_credits`); 0 before any.
        credit: by_planner { rendered, score, written_by_action },
        // The credit its submitted responses earn now, which a submission
        // records.
        creditLive: by_planner { private, score },
        // Whether any response it last submitted was entered (ANSWERS-1.9):
        // its credit is multiplied by it; always 1 where it needs none
        // (`matchBlanks`). A change to a response its credit reads only
        // through this is one no award reads
        // (`Document::clear_just_submitted`).
        entered: by_planner { private, score },
        // Whether any response in the iterations of a `<repeat>` in it was
        // entered at the last submission, which its submit writes: their
        // number is only the run's. Missing where it has none.
        enteredBelow: by_planner { private, score, written_by_action, read_by_action },
        weight: attr(1.0),
        numSubmissions: attr(0.0) { written_by_action, rendered },
        // `creditByAttempt` (#3760): how many submissions earned less than
        // full credit, the last included, as the current core counts them
        // (its check-work button's "Max credit available", CORE-REQUESTS
        // row 252); how many before the last did, which its submit counts;
        // the factor of the attempt that makes (1 without
        // `creditByAttempt`); and whether the last submission earned less
        // than full credit before the factor, which its submit reads
        // (always 0 without `creditByAttempt`, so nothing else it reads
        // changes a submit). Whether any factor is below 1, and the factor
        // the next submission takes, are its renderer's.
        numIncorrectSubmissions: by_planner { rendered },
        incorrectBeforeLast: by_planner { private, written_by_action, read_by_action },
        creditFactorUsed: by_planner { rendered },
        nextCreditFactor: by_planner { private, rendered },
        creditIsReducedByAttempt: by_planner { private, rendered, boolean },
        lastIncorrect: by_planner { private, read_by_action, boolean },
        // `numAwardsCredited` given by a reference (#3760): its value now,
        // and the count the last submission took, which its awards read
        // (both missing for a literal count, which planning reads).
        awardsCreditedLive: by_planner { private, read_by_action },
        awardsCreditedSubmitted: by_planner { private, written_by_action },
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
        // Whether it has no submission left; with `disableAfterCorrect`,
        // or once a submission was correct. Its `disabled` holds this too
        // (ADR 0122).
        closed: by_planner { boolean },
        delegateCheckWorkToAncestor: by_planner { rendered, boolean },
        delegateCheckWorkToInput: by_planner { rendered, boolean },
        delegateCheckWork: computed(OpSpec::Max, [delegateCheckWorkToAncestor, delegateCheckWorkToInput]) { rendered, boolean },
        // A hand-graded answer (ADR 0098): a literal 0/1, its credit 0,
        // and what a cascade reads of it as its progress, `responded`: 1
        // once the response it last submitted is not blank.
        // Read as an edit clears `justSubmitted`, so kept in a pruned load.
        handGraded: by_planner { read_by_action, boolean },
        responded: by_planner { boolean },
        // Whether it was ever submitted (the current core's
        // `responseHasBeenSubmitted`).
        responseHasBeenSubmitted: by_planner { boolean },
        // Whether it colors each input by the awards reading it (a literal
        // 0/1, ADR 0077): each input's credit is then its response's
        // `creditAchieved`, where its awards give one.
        colorInputsSeparately: by_planner { boolean },
        // Its awards' feedbacks (the structure-pages group): how many
        // they show, the first, and all of them joined by spaces (#2991);
        // a choice answer's, its submitted choice's (#2993).
        numFeedbacks: by_planner,
        feedback: by_planner,
        feedbacks: by_planner,
        // The same, as an index takes one (`$x.feedbacks[2]`):
        // joined by U+001E, planned where the document reads them.
        feedbackEntries: by_planner { text, private },
        // Whether it shows correctness and colors its inputs
        // (answer.show-correctness, answer.color-correctness): its own,
        // else its container's (INHERITANCE-1.5), and the `colorCorrectness`
        // written, its own or its container's, which applies only while
        // correctness is shown.
        showCorrectness: by_planner { rendered, boolean },
        colorCorrectness: by_planner { rendered, boolean },
        colorCorrectnessWritten: by_planner { private, boolean },
        // Whether one of its inputs has the reader's focus (their
        // `focusChanged`).
        focused: by_planner { boolean },
        // How many responses its last submission recorded: each of its
        // responses once it was submitted, else none.
        numSubmittedResponses: by_planner,
        // How many responses it records (#3706).
        numResponses: by_planner,
        // With several responses, their values joined by commas (the
        // submitted ones empty before the first submission): what a bare
        // `$a.currentResponses` and `$a.submittedResponses` show, as the
        // current core's lists do (row 100). Read by position; planned
        // only where the document names them (ADR 0127).
        currentResponses: by_planner { private, derived, text },
        submittedResponses: by_planner { private, derived, text },
        // What its button says: the `submitLabel` written, else as
        // correctness is shown (answer.submit-label).
        submitLabel: by_planner { text, rendered },
        // Attributes read back as the current core shows them (ADR 0124).
        matchPartial: echo("false"),
        disableAfterCorrect: echo("false"),
        displayDigitsForResponses: echo("10"),
        displayDigitsForCreditAchieved: echo("3"),
        inline: echo("false"),
        symbolicEquality: echo("false"),
        forceFullCheckWorkButton: echo("false"),
        forceSmallCheckWorkButton: echo("false"),
        simplifyOnCompare: echo_choice(crate::components::values::math::SIMPLIFY),
        expandOnCompare: echo("false"),
        unorderedCompare: echo("false"),
        matchByExactPositions: echo("false"),
        numAwardsCredited: echo("1"),
        allowedErrorInNumbers: echo("1e-12"),
        includeErrorInNumberExponents: echo("false"),
        allowedErrorIsAbsolute: echo("false"),
        numSignErrorsMatched: echo("0"),
        numPeriodicSetMatchesRequired: echo("3"),
        caseInsensitiveMatch: echo("false"),
        matchBlanks: echo("false"),
        selectMultiple: echo("false"),
        shuffleOrder: echo("false"),
        preserveLastChoice: echo("false"),
        disableWrongChoices: echo("false") { read_by_action },
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
        expanded: echo("false"),
        showPreview: echo("false"),
        labelIsName: echo("false"),
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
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
        colorInputsSeparately,
        // Read by its planner (answer.submit-label), references and all: no
        // literal of its record.
        submitLabel,
        submitLabelNoCorrectness,
        // A text answer's input taking several lines.
        expanded,
        // A choice answer's input drawn inline, as a dropdown.
        inline,
        forceFullCheckWorkButton,
        forceSmallCheckWorkButton
    }
    attributes {
        showCorrectness: OptFlag,
        colorCorrectness: OptFlag,
        // The factor of each attempt (#3760), read by its planner.
        creditByAttempt: Written,
        // The digits its credit shows where it is referenced (#3760), read
        // through its echo.
        displayDigitsForCreditAchieved: Written,
        // Whether a choice submitted for less than full credit is disabled
        // (#3760), read by its submit.
        disableWrongChoices: Written,
        // Whether its math inputs show a preview of what is typed, unless
        // one writes its own (CORE-REQUESTS row 36), read by the view.
        showPreview: Written,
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
    let mut requests = vec![view.request(at.submitted, view.submitted_value(at.response))];
    requests.extend(view.copy_sequence(RESPONSE_INDICES, SUBMITTED_INDICES));
    for child in view.children() {
        requests.extend(view.act(child, "submit"));
    }
    // Its responses in the iterations of a `<repeat>` in it (ANSWERS-1.2).
    let below = view.responses_below();
    for &r in &below {
        requests.extend(view.act(r, "submit"));
    }
    if !view.value(at.enteredBelow).is_nan() {
        let hand = view.value(at.handGraded) == 1.0;
        let entered = below.iter().any(|&r| view.holds_entry(r, hand));
        requests.push(view.request(at.enteredBelow, f64::from(u8::from(entered))));
    }
    // The submission before this one counts as incorrect when it earned
    // less than full credit before its factor (#3760).
    let before = view.value(at.numSubmissions) > 0.0 && view.value(at.lastIncorrect) == 1.0;
    requests.push(view.request(
        at.incorrectBeforeLast,
        view.value(at.incorrectBeforeLast) + f64::from(u8::from(before)),
    ));
    // Each choice of an input selecting several records where it is
    // chosen as submitted (#3755).
    for c in view.descendants_acting("submitChoice") {
        requests.extend(view.act(c, "submitChoice"));
    }
    // With `disableWrongChoices`, each choice submitted for less than
    // full credit is disabled (#3760).
    if view
        .attr_through("disableWrongChoices")
        .is_some_and(|t| !t.trim().eq_ignore_ascii_case("false"))
    {
        for c in view.descendants_acting("disableIfWrong") {
            requests.extend(view.act(c, "disableIfWrong"));
        }
    }
    // A count of awards credited given by a reference is the one this
    // submission takes (#3760); a missing one keeps the last.
    let count = view.value(at.awardsCreditedLive);
    if !count.is_nan() {
        requests.push(view.request(at.awardsCreditedSubmitted, count));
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

#[cfg(all(test, feature = "testing"))]
#[path = "answer.spec.rs"]
mod spec;
