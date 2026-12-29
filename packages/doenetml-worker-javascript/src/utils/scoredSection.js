import { codedDiagnostic } from "./diagnostics";
import { levelFromSource } from "./decidedByDoenetML";
import {
    attemptCountsForEvent,
    authorMaxNumAttempts,
    effectiveMaxNumAttempts,
    invertMaxNumAttempts,
    returnSubmitLabelStateVariableDefinitions,
} from "./answer";

/**
 * Builds the `returnDependencies` of a state variable that aggregates one
 * credit variable over a section's scored descendants.
 *
 * A section aggregates several credit variables — `creditAchieved`,
 * `creditAchievedForProgress`, `creditAchievedIfSubmit` — that differ only in
 * which variable is read off each descendant, so they all gather their
 * dependencies here. Each descendant's value arrives as `<variableName><index>`
 * alongside the `scoredDescendants` that give the indices their meaning; when
 * the gate is off, nothing but the gate is depended on. The gate is
 * `aggregateScores` for the credit that is reported and scored, and
 * `tracksProgress` for the credit a `<cascade>` and a heading bar read, which
 * a cascade's steps have without aggregating.
 *
 * `creditAchievedForCheckWork` is the one credit variable that does not come
 * through here: it usually takes no dependencies at all, and reads two
 * variables off a descendant when it does. See
 * {@link returnCheckWorkCreditStateVariableDefinition}.
 *
 * Requires `stateVariablesDeterminingDependencies` of `[gate,
 * "scoredDescendants"]` on the state variable using it.
 *
 * @param {string} variableName - the credit variable read off each scored descendant
 * @param {string} [gate] - the boolean state variable that turns the
 *   aggregation on, given to the definition under its own name
 * @param {string} [descendantVariableName] - the variable read off each
 *   descendant, when it is not `variableName`
 * @returns {({ stateValues }: { stateValues: any }) => any} a `returnDependencies` function
 */
function returnAggregateCreditDependencies(
    variableName,
    gate = "aggregateScores",
    descendantVariableName = variableName,
) {
    return function ({ stateValues }) {
        const dependencies = {
            [gate]: {
                dependencyType: "stateVariable",
                variableName: gate,
            },
        };

        if (stateValues[gate]) {
            dependencies.scoredDescendants = {
                dependencyType: "stateVariable",
                variableName: "scoredDescendants",
            };
            for (let [
                ind,
                descendant,
            ] of stateValues.scoredDescendants.entries()) {
                dependencies[variableName + ind] = {
                    dependencyType: "stateVariable",
                    componentIdx: descendant.componentIdx,
                    variableName: descendantVariableName,
                };
            }
        }

        return dependencies;
    };
}

/**
 * Whether an aggregating descendant enters the `scoredDescendants` of the
 * container above it.
 *
 * A container that aggregates scores but has nothing to weigh gets full
 * credit, since nothing in it can be lost (see
 * {@link aggregateCreditOverScoredDescendants}). That full credit is its own:
 * it must never reach the container above as credit the reader did not earn.
 * Its `weight` already sees to that, being 0 whenever it has nothing to weigh
 * (see the `weight` state variable), so here only what it is listed as is
 * decided:
 *
 * - no scored descendants at all (no answers anywhere inside): it is not a
 *   scored part, and is left out, so it is not counted as one of the
 *   document's items either;
 * - otherwise: listed, with its `weight` — 0 when its answers all have
 *   `weight="0"`, so a section-wide check work whose other parts weigh
 *   nothing too can still ask it for its equal-weighted credit.
 *
 * Either way the container behaves exactly as though the author had written
 * `weight="0"` on it: one with that attribute and nothing to weigh is left out
 * the same way, and one listed with weight 0 is indistinguishable from it.
 *
 * @param {object} descendant - a descendant whose `aggregateScores` is true,
 *   with `scoredDescendants` among its `stateValues`
 * @returns {boolean} whether to list it
 */
function aggregatingDescendantIsScored(descendant) {
    const ownScoredDescendants = descendant.stateValues.scoredDescendants;

    // A container whose contents can't be inspected is listed as it is.
    return (
        ownScoredDescendants === undefined || ownScoredDescendants.length > 0
    );
}

/**
 * The weight-averaged credit over the scored descendants gathered by
 * `returnAggregateCreditDependencies(variableName)`.
 *
 * A section whose total weight is not positive (it has no scored descendants,
 * or they all have weight 0) has no average to take and gets full credit:
 * nothing carries weight, so nothing can be lost. `creditAchieved`,
 * `creditAchievedForProgress` and `creditAchievedIfSubmit` all come from here,
 * so the credit a submission would record matches the `creditAchieved` it
 * leads to. `creditAchievedForCheckWork`, which the section-wide button shows,
 * has its own rule for this case; see {@link aggregateCreditForCheckWork}.
 *
 * @param {object} dependencyValues - the resolved dependencies
 * @param {string} variableName - the same name passed to the dependency builder
 * @returns {number} a credit between 0 and 1
 */
function aggregateCreditOverScoredDescendants(dependencyValues, variableName) {
    let creditSum = 0;
    let totalWeight = 0;

    for (let [ind, component] of dependencyValues.scoredDescendants.entries()) {
        const weight = component.stateValues.weight;
        creditSum += dependencyValues[variableName + ind] * weight;
        totalWeight += weight;
    }

    return totalWeight > 0 ? creditSum / totalWeight : 1;
}

/**
 * The credit a section-wide check-work button reports, and the credit the
 * answers under it are colored by.
 *
 * This is the weighted mean `creditAchieved` takes, except where a whole region
 * under the button carries no weight at all: a container whose scored
 * descendants all have `weight="0"`, whether that container is the section
 * itself or a subsection of one whose other parts are weighted. There the two
 * answer different questions. `creditAchieved` asks what the container is
 * *worth* — nothing carries weight, so nothing can be lost, and the reader is
 * credited in full, the same rule that credits a reader for a container holding
 * no answers at all. The button asks whether there is work here still to get
 * right, and an ungraded answer is still an answer, so with no weight to tell
 * the descendants apart it weighs them equally. A zero-weight descendant among
 * weighted ones still contributes nothing, exactly as it does to the score.
 * That includes a subsection whose answers all have `weight="0"`, which is
 * listed with weight 0 (see the `weight` state variable): it
 * behaves exactly as though the author had written `weight="0"` on it, so
 * wrapping zero-weight answers in a section never changes what the button
 * reports.
 *
 * Each descendant's credit arrives as `creditForCheckWork<index>`, carrying its
 * own `creditAchievedForCheckWork` when it has one — so a zero-weight
 * subsection passes its equal-weighted credit up in place of the full marks its
 * score claims — and its `creditAchieved` otherwise (an `<answer>`, or a
 * container that took the `null` path).
 *
 * @param {object} dependencyValues - the resolved dependencies
 * @returns {number} a credit between 0 and 1
 */
function aggregateCreditForCheckWork(dependencyValues) {
    const descendants = dependencyValues.scoredDescendants;

    const totalWeight = descendants.reduce(
        (sum, descendant) => sum + descendant.stateValues.weight,
        0,
    );
    // Negated so a `NaN` total takes the same branch a zero one does.
    const useUnitWeights = !(totalWeight > 0);
    // There is always at least one descendant to divide by: the caller only
    // reaches this when `checkWorkCreditNeedsAggregating` said so, and that
    // rules out an empty section.
    const weightSum = useUnitWeights ? descendants.length : totalWeight;

    let creditSum = 0;

    for (const [ind, descendant] of descendants.entries()) {
        const { stateValues } = dependencyValues["creditForCheckWork" + ind];
        const credit =
            stateValues.creditAchievedForCheckWork ??
            stateValues.creditAchieved;

        creditSum +=
            credit * (useUnitWeights ? 1 : descendant.stateValues.weight);
    }

    return creditSum / weightSum;
}

/**
 * Whether `creditAchievedForCheckWork` has to aggregate over the scored
 * descendants at all, decided from values that are already resolved so that the
 * usual case costs nothing.
 *
 * Outside the rare shape {@link aggregateCreditForCheckWork} describes, the
 * value would be exactly `creditAchieved`. Rather than build a fourth
 * aggregation graph beside the three that already fan out from every scored
 * container (`creditAchieved`, `creditAchievedForProgress`,
 * `creditAchievedIfSubmit`), and so add another staleness path to walk on every
 * submission, those cases take no dependencies and resolve to `null`; the
 * renderer and `Input.js` read `creditAchievedForCheckWork ?? creditAchieved`
 * and land on the same number.
 *
 * Everything consulted here is already resolved for every scored container —
 * `creditAchieved` is itself keyed on `aggregateScores` and `scoredDescendants`,
 * and `showCheckWork` on `suppressAnswerSubmitButtons` — so reaching the `null`
 * answer costs no more than the test. The one place the chain is entered
 * despite ordinary weights is a section-wide check work holding an aggregating
 * subsection, since only that subsection can say whether it is a zero-weight
 * region; the recursion then stops at the first level that is not.
 *
 * @param {object} stateValues - `suppressAnswerSubmitButtons`,
 *   `scoredDescendants`, and (unless `alwaysAggregate`) `aggregateScores`
 * @param {boolean} alwaysAggregate - for the document, which has no
 *   `aggregateScores` to consult
 * @returns {boolean} whether the aggregating dependencies are needed
 */
function checkWorkCreditNeedsAggregating(stateValues, alwaysAggregate) {
    // Outside a section-wide check work there is no section-wide button and no
    // section-driven answer coloring, so nothing reads this.
    if (!stateValues.suppressAnswerSubmitButtons) {
        return false;
    }

    // A non-aggregating container nested inside one: `scoredDescendants`
    // flattens it away in favor of its own scored descendants, so nothing reads
    // this either.
    if (!alwaysAggregate && !stateValues.aggregateScores) {
        return false;
    }

    const descendants = stateValues.scoredDescendants;

    // Nothing scored: `creditAchieved` already credits it in full, which is the
    // answer here too.
    if (descendants.length === 0) {
        return false;
    }

    // Something carries weight, so the weighted mean applies — and with every
    // descendant a leaf, that mean *is* `creditAchieved`. An aggregating
    // descendant still has to be asked, because it may be a subsection whose own
    // descendants all carry `weight="0"`.
    const anyPositiveWeight = descendants.some(
        (descendant) => descendant.stateValues.weight > 0,
    );
    const anyAggregatingDescendant = descendants.some(
        // The same test `scoredDescendants` uses to tell a container it keeps
        // from a leaf it cannot look inside.
        (descendant) => descendant.stateValues.scoredDescendants !== undefined,
    );

    return !anyPositiveWeight || anyAggregatingDescendant;
}

/**
 * The `creditAchievedForCheckWork` state variable: the credit a section-wide
 * check-work button reports, which is `null` — meaning "read `creditAchieved`
 * instead" — in every case but the one described on
 * {@link aggregateCreditForCheckWork}.
 *
 * Shared so the document, which always aggregates and so cannot use the
 * `aggregateScores` the shared set defines, gets the same rule rather than a
 * second copy of it.
 *
 * @param {object} [options]
 * @param {boolean} [options.alwaysAggregate] - skip the `aggregateScores` check
 * @returns {object} a state variable definition
 */
export function returnCheckWorkCreditStateVariableDefinition({
    alwaysAggregate = false,
} = {}) {
    const stateVariablesDeterminingDependencies = [
        "suppressAnswerSubmitButtons",
        "scoredDescendants",
    ];
    if (!alwaysAggregate) {
        stateVariablesDeterminingDependencies.push("aggregateScores");
    }

    return {
        forRenderer: true,
        defaultValue: null,
        stateVariablesDeterminingDependencies,
        returnDependencies({ stateValues }) {
            if (
                !checkWorkCreditNeedsAggregating(stateValues, alwaysAggregate)
            ) {
                return {};
            }

            const dependencies = {
                scoredDescendants: {
                    dependencyType: "stateVariable",
                    variableName: "scoredDescendants",
                },
            };

            for (const [
                ind,
                descendant,
            ] of stateValues.scoredDescendants.entries()) {
                dependencies["creditForCheckWork" + ind] = {
                    dependencyType: "multipleStateVariables",
                    componentIdx: descendant.componentIdx,
                    variableNames: [
                        "creditAchievedForCheckWork",
                        "creditAchieved",
                    ],
                    // An `<answer>` has only the latter, which is what its
                    // check-work credit would be anyway.
                    variablesOptional: true,
                };
            }

            return dependencies;
        },
        definition({ dependencyValues }) {
            if (dependencyValues.scoredDescendants === undefined) {
                return { setValue: { creditAchievedForCheckWork: null } };
            }

            return {
                setValue: {
                    creditAchievedForCheckWork:
                        aggregateCreditForCheckWork(dependencyValues),
                },
            };
        },
    };
}

/**
 * Attributes implementing a "scored section": score aggregation plus the
 * "section-wide check work" feature.
 *
 * This is shared by all containers that can host section-wide check work
 * (sections, `<p>`, `<ol>`, `<ul>`, `<li>`, `<div>`, `<span>`, and the
 * document), so the feature is defined in exactly one place. The document
 * reuses this set but removes the score-aggregation attributes it does not
 * expose; see `Document.js`.
 */
export function returnScoredSectionAttributes() {
    return {
        aggregateScores: {
            createComponentOfType: "boolean",
            createStateVariable: "aggregateScoresPreliminary",
            defaultValue: false,
            groupName: "scoring",
            description:
                "Whether to aggregate scores of scored descendants into a section credit-achieved value.",
        },
        weight: {
            createComponentOfType: "number",
            // The public `weight` is the weight the section actually carries,
            // which is this only when it aggregates and has something to weigh.
            createStateVariable: "weightPreliminary",
            defaultValue: 1,
            groupName: "scoring",
            description:
                "Relative weight of this section in the score of the section or document around it. Used only when the section aggregates its scores (`aggregateScores`, which `<problem>` does by default); otherwise its answers count individually, and a `weight` written on it is ignored, with a warning (an info when `aggregateScores` is set by a value that can change).",
        },

        sectionWideCheckWork: {
            createComponentOfType: "boolean",
            createStateVariable: "sectionWideCheckWork",
            defaultValue: false,
            public: true,
            groupName: "scoring",
            description:
                "Whether to show a single section-wide check-work button instead of per-answer buttons.",
        },
        maxNumAttempts: {
            createComponentOfType: "integer",
            // No state variable of its own: the public `maxNumAttempts`
            // combines this attribute with the host's flag of the same name.
            defaultValue: Infinity,
            groupName: "scoring",
            description:
                "Maximum number of times the section-wide check-work button can be submitted. Once reached, all enclosed answers are disabled.",
        },
        showCorrectness: {
            createComponentOfType: "boolean",
            createStateVariable: "showCorrectnessPreliminary",
            // This default is shown to authors but is not used to resolve the
            // value: when the attribute is unspecified, the `showCorrectness`
            // state variable ignores this (defaulted) value and falls back to
            // the enclosing ancestor and then the `showCorrectness` flag (which
            // defaults to `true`). It is set to `true` to reflect that effective
            // default.
            defaultValue: true,
            groupName: "scoring",
            description:
                "Whether to display correctness indicators for the answers it contains.",
        },
        colorCorrectness: {
            createComponentOfType: "boolean",
            createStateVariable: "colorCorrectnessPreliminary",
            // See the note on `showCorrectness`: this default is shown to
            // authors but the resolved value falls back to the ancestor and
            // then to whether correctness is shown.
            defaultValue: true,
            groupName: "scoring",
            description:
                "Whether to color-code the answers it contains based on correctness.",
        },
        colorAnswersSeparately: {
            createComponentOfType: "boolean",
            createStateVariable: "colorAnswersSeparately",
            defaultValue: false,
            groupName: "scoring",
            description:
                "When section-wide check work is enabled, color each answer based on its own correctness rather than the section's overall credit.",
        },
        submitLabel: {
            createComponentOfType: "text",
            createStateVariable: "submitLabelPreLocalize",
            // See the note in `returnStandardAnswerAttributes`: this default
            // is shown to authors, but an unspecified attribute resolves to
            // the label in the document's own language rather than to this
            // English.
            defaultValue: "Check Work",
            groupName: "scoring",
            description:
                "Label for the section-wide submit button. Its default is “Check Work” when correctness is shown and “Submit Response” when it is not.",
        },
        displayDigitsForCreditAchieved: {
            createComponentOfType: "integer",
            createStateVariable: "displayDigitsForCreditAchieved",
            defaultValue: 3,
            public: true,
            groupName: "scoring",
            description:
                "Number of significant digits to display for the credit achieved value.",
        },
    };
}

/**
 * State variables implementing a "scored section": the section-wide check work
 * feature plus score aggregation, shared by containers (sections, `<p>`,
 * `<ol>`, `<ul>`, `<li>`, `<div>`, `<span>`, and the document). Pairs with
 * {@link returnScoredSectionAttributes}.
 *
 * The section-wide check work portion includes the section-wide submit button
 * (`createSubmitAllButton`), the suppression of per-answer submit buttons
 * (`suppressAnswerSubmitButtons`), and the attempt cap (`numSubmissions`,
 * `numAttemptsLeft`) — which, when exhausted, disables the enclosed answers via
 * their own propagated `numAttemptsLeft`. The aggregation portion includes
 * `scoredDescendants`, `aggregateScores`, `creditAchieved`, and related
 * variables — including `creditAchievedForCheckWork`, the credit the
 * section-wide button reports when weights alone would say the section is
 * already worth full marks. The document reuses this set but deletes
 * `aggregateScores` and overrides the credit variables that consult it; see
 * `Document.js`.
 */
export function returnScoredSectionStateVariableDefinition() {
    const stateVariableDefinitions = {};

    // The section-wide button carries the same label an `<answer>` does, and
    // resolves it the same way.
    Object.assign(
        stateVariableDefinitions,
        returnSubmitLabelStateVariableDefinitions({
            button: "the section-wide submit button",
        }),
    );

    stateVariableDefinitions.scoredDescendants = {
        returnDependencies: () => ({
            scoredDescendants: {
                dependencyType: "descendant",
                componentTypes: [
                    "_sectioningComponent",
                    "answer",
                    "setup",
                    "_blockScoredComponent",
                    "p",
                    "ol",
                    "ul",
                    "li",
                    "div",
                    "span",
                ],
                variableNames: [
                    "scoredDescendants",
                    "aggregateScores",
                    "weight",
                ],
                recurseToMatchedChildren: false,
                variablesOptional: true,
            },
        }),
        definition({ dependencyValues }) {
            let scoredDescendants = [];
            for (let descendant of dependencyValues.scoredDescendants) {
                // added setup just so that can skip them
                if (descendant.componentType === "setup") {
                    continue;
                }
                if (descendant.stateValues.aggregateScores) {
                    if (aggregatingDescendantIsScored(descendant)) {
                        scoredDescendants.push(descendant);
                    }
                } else if (
                    descendant.stateValues.scoredDescendants === undefined
                ) {
                    scoredDescendants.push(descendant);
                } else {
                    scoredDescendants.push(
                        ...descendant.stateValues.scoredDescendants,
                    );
                }
            }

            return { setValue: { scoredDescendants } };
        },
    };

    stateVariableDefinitions.answerDescendants = {
        returnDependencies: () => ({
            answerDescendants: {
                dependencyType: "descendant",
                componentTypes: ["answer", "_blockScoredComponent"],
                variableNames: ["justSubmitted"],
                recurseToMatchedChildren: false,
            },
        }),
        definition({ dependencyValues }) {
            return {
                setValue: {
                    answerDescendants: dependencyValues.answerDescendants,
                },
            };
        },
    };

    stateVariableDefinitions.justSubmitted = {
        forRenderer: true,
        returnDependencies: () => ({
            answerDescendants: {
                dependencyType: "stateVariable",
                variableName: "answerDescendants",
            },
        }),
        definition({ dependencyValues }) {
            return {
                setValue: {
                    justSubmitted: dependencyValues.answerDescendants.every(
                        (x) => x.stateValues.justSubmitted,
                    ),
                },
            };
        },
    };

    stateVariableDefinitions.numSubmissions = {
        description:
            "Number of times the section-wide check-work button has been submitted.",
        public: true,
        shadowingInstructions: {
            createComponentOfType: "integer",
        },
        defaultValue: 0,
        hasEssential: true,
        returnDependencies: () => ({}),
        definition: () => ({
            useEssentialOrDefaultValue: {
                numSubmissions: true,
            },
        }),
        inverseDefinition: ({ desiredStateVariableValues }) => ({
            success: true,
            instructions: [
                {
                    setEssentialValue: "numSubmissions",
                    value: desiredStateVariableValues.numSubmissions,
                },
            ],
        }),
    };

    stateVariableDefinitions.maxNumAttempts = {
        description:
            "Maximum number of times the section-wide check-work button can be submitted: the smaller of the `maxNumAttempts` attribute and any limit the hosting page sets. Once reached, all enclosed answers are disabled.",
        public: true,
        groupName: "scoring",
        shadowingInstructions: {
            createComponentOfType: "integer",
        },
        // Holds a limit set by changing `maxNumAttempts` when the author gave
        // no attribute (see `invertMaxNumAttempts`).
        hasEssential: true,
        defaultValue: Infinity,
        provideEssentialValuesInDefinition: true,
        returnDependencies: () => ({
            maxNumAttemptsAttr: {
                dependencyType: "attributeComponent",
                attributeName: "maxNumAttempts",
                variableNames: ["value"],
            },
            // The host's cap on submissions. It caps the section-wide
            // check-work button, which stands in for the per-answer buttons it
            // suppresses.
            flagMaxNumAttempts: {
                dependencyType: "flag",
                flagName: "maxNumAttempts",
            },
            sectionWideCheckWork: {
                dependencyType: "stateVariable",
                variableName: "sectionWideCheckWork",
            },
        }),
        definition({ dependencyValues, essentialValues }) {
            // The host's cap applies only where this container's own button
            // replaces the answers' buttons, so a container without
            // `sectionWideCheckWork` reports the author's value as before.
            const authorValue = authorMaxNumAttempts(
                dependencyValues,
                essentialValues,
            );
            const maxNumAttempts = dependencyValues.sectionWideCheckWork
                ? effectiveMaxNumAttempts(
                      authorValue,
                      dependencyValues.flagMaxNumAttempts,
                  )
                : authorValue;
            return { setValue: { maxNumAttempts } };
        },
        inverseDefinition: invertMaxNumAttempts,
    };

    stateVariableDefinitions.numAttemptsLeft = {
        description:
            "Remaining number of section-wide submissions before the maximum is reached.",
        public: true,
        shadowingInstructions: {
            createComponentOfType: "integer",
        },
        forRenderer: true,
        returnDependencies: () => ({
            numSubmissions: {
                dependencyType: "stateVariable",
                variableName: "numSubmissions",
            },
            maxNumAttempts: {
                dependencyType: "stateVariable",
                variableName: "maxNumAttempts",
            },
            sectionWideCheckWork: {
                dependencyType: "stateVariable",
                variableName: "sectionWideCheckWork",
            },
            // The nearest enclosing scored container. If it suppresses answer
            // submit buttons, then this container is itself inside a
            // section-wide check work, so its own section-wide button (and thus
            // its `maxNumAttempts`) is not shown — the enclosing container
            // controls the number of attempts.
            ancestorSuppressingAnswerSubmitButtons: {
                dependencyType: "ancestor",
                variableNames: [
                    "suppressAnswerSubmitButtons",
                    "numAttemptsLeft",
                ],
            },
            // Whether the author set `maxNumAttempts`, for the
            // ignored-`maxNumAttempts` warning, which it targets at the
            // attribute itself rather than the whole container.
            maxNumAttemptsAttr: {
                dependencyType: "attributeComponent",
                attributeName: "maxNumAttempts",
            },
        }),
        definition({ dependencyValues }) {
            let sendDiagnostics = [];

            let insideSectionWideCheckWork =
                dependencyValues.ancestorSuppressingAnswerSubmitButtons
                    ?.stateValues.suppressAnswerSubmitButtons;

            if (
                dependencyValues.maxNumAttemptsAttr &&
                dependencyValues.sectionWideCheckWork &&
                insideSectionWideCheckWork
            ) {
                sendDiagnostics.push(
                    codedDiagnostic({
                        type: "warning",
                        code: "doenet-w0081",
                        position: dependencyValues.maxNumAttemptsAttr?.position,
                    }),
                );
            }

            let numAttemptsLeft;
            if (insideSectionWideCheckWork) {
                // Inside an enclosing section-wide check work, this container's
                // own `maxNumAttempts` is ignored; report the enclosing
                // container's remaining attempts so the value is accurate.
                numAttemptsLeft =
                    dependencyValues.ancestorSuppressingAnswerSubmitButtons
                        .stateValues.numAttemptsLeft;
            } else {
                // Clamp at 0: a public "remaining attempts" value should never
                // go negative, even if `maxNumAttempts` is lowered below the
                // number of submissions already made (or a persisted
                // `numSubmissions` exceeds it).
                numAttemptsLeft = Math.max(
                    0,
                    dependencyValues.maxNumAttempts -
                        dependencyValues.numSubmissions,
                );
            }

            return {
                setValue: { numAttemptsLeft },
                sendDiagnostics,
            };
        },
    };

    stateVariableDefinitions.showCorrectness = {
        description:
            "Whether correctness is shown for the answers this section contains, after combining the attribute with any enclosing section's setting and with the activity-wide flag.",
        public: true,
        shadowingInstructions: {
            createComponentOfType: "boolean",
        },
        forRenderer: true,
        returnDependencies: () => ({
            showCorrectnessPreliminary: {
                dependencyType: "stateVariable",
                variableName: "showCorrectnessPreliminary",
            },
            showCorrectnessFlag: {
                dependencyType: "flag",
                flagName: "showCorrectness",
            },
            showCorrectnessAncestor: {
                dependencyType: "ancestor",
                variableNames: ["showCorrectness"],
            },
        }),
        definition({ dependencyValues, usedDefault }) {
            let showCorrectness;
            if (!usedDefault.showCorrectnessPreliminary) {
                showCorrectness = dependencyValues.showCorrectnessPreliminary;
            } else if (dependencyValues.showCorrectnessAncestor) {
                showCorrectness =
                    dependencyValues.showCorrectnessAncestor.stateValues
                        .showCorrectness;
            } else {
                showCorrectness =
                    dependencyValues.showCorrectnessFlag !== false;
            }
            return { setValue: { showCorrectness } };
        },
    };

    stateVariableDefinitions.colorCorrectness = {
        description:
            "Whether the answers this section contains are color-coded by correctness, after combining the attribute with any enclosing section's setting and with whether correctness is shown at all.",
        public: true,
        shadowingInstructions: {
            createComponentOfType: "boolean",
        },
        forRenderer: true,
        returnDependencies: () => ({
            colorCorrectnessPreliminary: {
                dependencyType: "stateVariable",
                variableName: "colorCorrectnessPreliminary",
            },
            showCorrectness: {
                dependencyType: "stateVariable",
                variableName: "showCorrectness",
            },
            colorCorrectnessAncestor: {
                dependencyType: "ancestor",
                variableNames: ["colorCorrectness"],
            },
        }),
        definition({ dependencyValues, usedDefault }) {
            let colorCorrectness = true;
            if (!dependencyValues.showCorrectness) {
                colorCorrectness = false;
            } else if (!usedDefault.colorCorrectnessPreliminary) {
                colorCorrectness = dependencyValues.colorCorrectnessPreliminary;
            } else if (dependencyValues.colorCorrectnessAncestor) {
                colorCorrectness =
                    dependencyValues.colorCorrectnessAncestor.stateValues
                        .colorCorrectness;
            }

            return { setValue: { colorCorrectness } };
        },
    };

    stateVariableDefinitions.displayDecimalsForCreditAchieved = {
        returnDependencies: () => ({}),
        definition: () => ({
            setValue: { displayDecimalsForCreditAchieved: -Infinity },
        }),
    };

    /**
     * The weight this section carries in the score of the section or document
     * around it: the authored `weight` when it aggregates its scores and has
     * something to weigh, and 0 otherwise.
     *
     * - A section that does not aggregate is looked through: its answers count
     *   individually, so it carries no weight of its own. An authored `weight`
     *   there is ignored, which is worth telling the author, since nothing
     *   else would.
     * - A section that aggregates but has nothing to weigh (no answers, or
     *   only `weight="0"` answers) behaves exactly as though it had
     *   `weight="0"`, so its full credit of its own never reaches the
     *   container above as unearned credit. No warning here: the answers that
     *   would give it weight may simply not be shown yet, as in a
     *   `<conditionalContent>` or an unopened `<solution>`.
     *
     * The weights summed are those of its own `scoredDescendants`, each of
     * which is a `weight` like this one or an answer's, so a section holding
     * only sections with nothing to weigh has nothing to weigh either.
     */
    stateVariableDefinitions.weight = {
        description:
            'The weight this section carries in the score of the section or document around it: its `weight` attribute (default 1) when it aggregates its scores and has something to weigh, and 0 when it does not aggregate (its answers then count individually) or holds no answers, or only answers with `weight="0"`.',
        public: true,
        shadowingInstructions: {
            createComponentOfType: "number",
        },
        stateVariablesDeterminingDependencies: ["aggregateScores"],
        returnDependencies({ stateValues }) {
            const dependencies = {
                weightPreliminary: {
                    dependencyType: "stateVariable",
                    variableName: "weightPreliminary",
                },
                aggregateScores: {
                    dependencyType: "stateVariable",
                    variableName: "aggregateScores",
                },
            };
            if (stateValues.aggregateScores) {
                dependencies.scoredDescendants = {
                    dependencyType: "stateVariable",
                    variableName: "scoredDescendants",
                };
            } else {
                // Whether the section's not aggregating is written in the
                // DoenetML, so an ignored `weight` is a warning, or comes
                // from values that can change, so it is an info (DIAGNOSTICS-2.2).
                dependencies.aggregateScoresDecidedByDoenetML = {
                    dependencyType: "decidedByDoenetML",
                    attributeNames: ["aggregateScores", "sectionWideCheckWork"],
                };
            }
            return dependencies;
        },
        definition({ dependencyValues, usedDefault }) {
            if (!dependencyValues.aggregateScores) {
                return {
                    setValue: { weight: 0 },
                    // Replaced each time this runs, so it goes away if the
                    // section comes to aggregate, as when `aggregateScores`
                    // is bound to a value that changes.
                    conditionDiagnostics: usedDefault.weightPreliminary
                        ? []
                        : [
                              codedDiagnostic({
                                  type: levelFromSource(
                                      dependencyValues.aggregateScoresDecidedByDoenetML,
                                  ),
                                  code: "doenet-w0254",
                              }),
                          ],
                };
            }

            const totalWeight = dependencyValues.scoredDescendants.reduce(
                (sum, scored) => sum + scored.stateValues.weight,
                0,
            );

            return {
                setValue: {
                    // Negated so a `NaN` total takes the same branch a zero
                    // one does.
                    weight: !(totalWeight > 0)
                        ? 0
                        : dependencyValues.weightPreliminary,
                },
                conditionDiagnostics: [],
            };
        },
    };

    stateVariableDefinitions.aggregateScores = {
        description:
            "Whether scores of scored descendants are aggregated into this section's credit value.",
        public: true,
        shadowingInstructions: {
            createComponentOfType: "boolean",
        },
        returnDependencies: () => ({
            aggregateScoresPreliminary: {
                dependencyType: "stateVariable",
                variableName: "aggregateScoresPreliminary",
            },
            sectionWideCheckWork: {
                dependencyType: "stateVariable",
                variableName: "sectionWideCheckWork",
            },
        }),
        definition({ dependencyValues }) {
            return {
                setValue: {
                    aggregateScores:
                        dependencyValues.aggregateScoresPreliminary ||
                        dependencyValues.sectionWideCheckWork,
                },
            };
        },
    };

    // Whether this section keeps track of its own progress: the credit of
    // what is inside it, which a `<cascade>` reads to decide whether this
    // section, as one of its steps, is complete, and which a heading bar
    // shows. A section that aggregates its scores has it anyway. A step of a
    // cascade has it without aggregating (`childrenTrackProgress`), so a
    // cascade can reveal its steps one at a time without changing how the
    // document is scored: its steps' answers still count individually.
    stateVariableDefinitions.tracksProgress = {
        returnDependencies: () => ({
            aggregateScores: {
                dependencyType: "stateVariable",
                variableName: "aggregateScores",
            },
            parentChildrenTrackProgress: {
                dependencyType: "parentStateVariable",
                variableName: "childrenTrackProgress",
            },
        }),
        definition({ dependencyValues }) {
            return {
                setValue: {
                    tracksProgress: Boolean(
                        dependencyValues.aggregateScores ||
                        dependencyValues.parentChildrenTrackProgress,
                    ),
                },
            };
        },
    };

    stateVariableDefinitions.creditAchieved = {
        description:
            "Aggregate credit achieved (between 0 and 1) for scored descendants of this section.",
        public: true,
        shadowingInstructions: {
            createComponentOfType: "number",
            addAttributeComponentsShadowingStateVariables: {
                displayDigits: {
                    stateVariableToShadow: "displayDigitsForCreditAchieved",
                },
                displayDecimals: {
                    stateVariableToShadow: "displayDecimalsForCreditAchieved",
                },
            },
        },
        forRenderer: true,
        defaultValue: 0,
        hasEssential: true,
        additionalStateVariablesDefined: [
            {
                variableName: "percentCreditAchieved",
                description:
                    "Aggregate credit achieved as a percentage (between 0 and 100).",
                public: true,
                shadowingInstructions: {
                    createComponentOfType: "number",
                    addAttributeComponentsShadowingStateVariables: {
                        displayDigits: {
                            stateVariableToShadow:
                                "displayDigitsForCreditAchieved",
                        },
                        displayDecimals: {
                            stateVariableToShadow:
                                "displayDecimalsForCreditAchieved",
                        },
                    },
                },
                defaultValue: 0,
                hasEssential: true,
            },
        ],
        stateVariablesDeterminingDependencies: [
            "aggregateScores",
            "scoredDescendants",
        ],
        returnDependencies: returnAggregateCreditDependencies("creditAchieved"),
        definition({ dependencyValues }) {
            if (!dependencyValues.aggregateScores) {
                return {
                    setValue: {
                        creditAchieved: 0,
                        percentCreditAchieved: 0,
                    },
                };
            }

            const creditAchieved = aggregateCreditOverScoredDescendants(
                dependencyValues,
                "creditAchieved",
            );

            return {
                setValue: {
                    creditAchieved,
                    percentCreditAchieved: creditAchieved * 100,
                },
            };
        },
    };

    stateVariableDefinitions.creditAchievedForProgress = {
        description:
            "Aggregate credit achieved (between 0 and 1) for scored descendants of this section, used when deciding whether the section has been completed. 0 unless the section tracks its progress: it aggregates its scores, or it is a step of a `<cascade>`. Differs from the credit of those descendants (the section's `creditAchieved`, when it aggregates) only in that a hand-graded answer counts as fully correct once a non-blank response has been submitted.",
        defaultValue: 0,
        stateVariablesDeterminingDependencies: [
            "tracksProgress",
            "scoredDescendants",
        ],
        returnDependencies: returnAggregateCreditDependencies(
            "creditAchievedForProgress",
            "tracksProgress",
        ),
        definition({ dependencyValues }) {
            if (!dependencyValues.tracksProgress) {
                return { setValue: { creditAchievedForProgress: 0 } };
            }

            return {
                setValue: {
                    creditAchievedForProgress:
                        aggregateCreditOverScoredDescendants(
                            dependencyValues,
                            "creditAchievedForProgress",
                        ),
                },
            };
        },
    };

    // The credit of what is inside a section that tracks its progress but
    // does not aggregate, a step of a `<cascade>`, read only by a heading
    // bar told to wait for real credit (`completedColorRequiresCredit`). A
    // section that aggregates has it as `creditAchieved` instead. The public
    // `creditAchieved` of such a step stays 0, as for any section that does
    // not aggregate: its answers are scored individually.
    stateVariableDefinitions.creditAchievedForTrackedProgress = {
        defaultValue: 0,
        stateVariablesDeterminingDependencies: [
            "tracksProgress",
            "scoredDescendants",
        ],
        returnDependencies: returnAggregateCreditDependencies(
            "creditAchievedForTrackedProgress",
            "tracksProgress",
            "creditAchieved",
        ),
        definition({ dependencyValues }) {
            if (!dependencyValues.tracksProgress) {
                return { setValue: { creditAchievedForTrackedProgress: 0 } };
            }

            return {
                setValue: {
                    creditAchievedForTrackedProgress:
                        aggregateCreditOverScoredDescendants(
                            dependencyValues,
                            "creditAchievedForTrackedProgress",
                        ),
                },
            };
        },
    };

    stateVariableDefinitions.creditAchievedForCheckWork =
        returnCheckWorkCreditStateVariableDefinition();

    stateVariableDefinitions.creditAchievedIfSubmit = {
        defaultValue: 0,
        stateVariablesDeterminingDependencies: [
            "aggregateScores",
            "scoredDescendants",
        ],
        returnDependencies: returnAggregateCreditDependencies(
            "creditAchievedIfSubmit",
        ),
        definition({ dependencyValues }) {
            if (!dependencyValues.aggregateScores) {
                return {
                    setValue: {
                        creditAchievedIfSubmit: 0,
                    },
                };
            }

            return {
                setValue: {
                    creditAchievedIfSubmit:
                        aggregateCreditOverScoredDescendants(
                            dependencyValues,
                            "creditAchievedIfSubmit",
                        ),
                },
            };
        },
    };

    stateVariableDefinitions.createSubmitAllButton = {
        forRenderer: true,
        additionalStateVariablesDefined: [
            "suppressAnswerSubmitButtons",
            "descendantColorCorrectnessBasedOnIdx",
        ],
        returnDependencies: () => ({
            sectionWideCheckWork: {
                dependencyType: "stateVariable",
                variableName: "sectionWideCheckWork",
            },
            colorAnswersSeparately: {
                dependencyType: "stateVariable",
                variableName: "colorAnswersSeparately",
            },
            ancestorDeterminingSubmit: {
                dependencyType: "ancestor",
                variableNames: [
                    "suppressAnswerSubmitButtons",
                    "descendantColorCorrectnessBasedOnIdx",
                ],
            },
        }),
        definition({ dependencyValues, componentIdx }) {
            let createSubmitAllButton = false;
            let suppressAnswerSubmitButtons = false;
            let descendantColorCorrectnessBasedOnIdx = null;
            if (
                dependencyValues.ancestorDeterminingSubmit?.stateValues
                    .suppressAnswerSubmitButtons
            ) {
                suppressAnswerSubmitButtons = true;
                descendantColorCorrectnessBasedOnIdx =
                    dependencyValues.ancestorDeterminingSubmit.stateValues
                        .descendantColorCorrectnessBasedOnIdx;
            } else if (dependencyValues.sectionWideCheckWork) {
                createSubmitAllButton = true;
                suppressAnswerSubmitButtons = true;
                if (!dependencyValues.colorAnswersSeparately) {
                    descendantColorCorrectnessBasedOnIdx = componentIdx;
                }
            }

            return {
                setValue: {
                    createSubmitAllButton,
                    suppressAnswerSubmitButtons,
                    descendantColorCorrectnessBasedOnIdx,
                },
            };
        },
    };

    stateVariableDefinitions.suppressCheckWork = {
        forRenderer: true,
        returnDependencies: () => ({
            autoSubmit: {
                dependencyType: "flag",
                flagName: "autoSubmit",
            },
        }),
        definition({ dependencyValues }) {
            return {
                setValue: {
                    suppressCheckWork: dependencyValues.autoSubmit,
                },
            };
        },
    };

    stateVariableDefinitions.showCheckWork = {
        forRenderer: true,
        returnDependencies: () => ({
            createSubmitAllButton: {
                dependencyType: "stateVariable",
                variableName: "createSubmitAllButton",
            },
            suppressCheckWork: {
                dependencyType: "stateVariable",
                variableName: "suppressCheckWork",
            },
        }),
        definition({ dependencyValues }) {
            return {
                setValue: {
                    showCheckWork:
                        dependencyValues.createSubmitAllButton &&
                        !dependencyValues.suppressCheckWork,
                },
            };
        },
    };

    return stateVariableDefinitions;
}

export async function submitAllAnswers({
    component,
    actionId,
    sourceInformation = {},
    skipRendererUpdate = false,
}) {
    // Each press of the section-wide check-work button counts as one attempt.
    // Once attempts are exhausted, do nothing (the answers are already disabled).
    const numAttemptsLeft = await component.stateValues.numAttemptsLeft;
    if (numAttemptsLeft < 1) {
        return;
    }

    // A container with its own section-wide check-work button counts this
    // submission against its attempts, which are the attempts its answers
    // report. A container nested inside a section-wide check work reports the
    // enclosing container's attempts, which this submission does not use.
    const createSubmitAllButton =
        await component.stateValues.createSubmitAllButton;
    const insideSectionWideCheckWork =
        !createSubmitAllButton &&
        (await component.stateValues.suppressAnswerSubmitButtons);

    component.coreFunctions.requestRecordEvent({
        verb: "submitted",
        object: {
            componentIdx: component.componentIdx,
            componentType: component.componentType,
        },
        result: {
            creditAchieved: await component.stateValues.creditAchievedIfSubmit,
            ...attemptCountsForEvent({
                numSubmissions:
                    (await component.stateValues.numSubmissions) + 1,
                maxNumAttempts: await component.stateValues.maxNumAttempts,
                numAttemptsLeftBefore: numAttemptsLeft,
                usesAttempt: !insideSectionWideCheckWork,
            }),
        },
    });

    // Submit the answers before counting the attempt. If counting the attempt
    // exhausts the limit, the answers become disabled, so they must be
    // submitted (and graded) while still enabled.
    let answersToSubmit = [];
    for (let answer of await component.stateValues.answerDescendants) {
        if (!(await answer.stateValues.justSubmitted)) {
            answersToSubmit.push(answer);
        }
    }

    for (let answer of answersToSubmit) {
        await component.coreFunctions.performAction({
            componentIdx: answer.componentIdx,
            actionName: "submitAnswer",
            args: {
                actionId,
                sourceInformation,
                // Defer renderer updates to the numSubmissions update below so
                // the rendered answer validation state and attempts message
                // update together.
                skipRendererUpdate: true,
                usesContainerAttempt: createSubmitAllButton,
            },
        });
    }

    await component.coreFunctions.performUpdate({
        updateInstructions: [
            {
                updateType: "updateValue",
                componentIdx: component.componentIdx,
                stateVariable: "numSubmissions",
                value: (await component.stateValues.numSubmissions) + 1,
            },
        ],
        skipRendererUpdate,
    });
}
