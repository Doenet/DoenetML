import { serializedComponentsReplacer } from "@doenet/utils";
import sha1 from "crypto-js/sha1";
import Base64 from "crypto-js/enc-base64";
import stringify from "json-stringify-deterministic";
import { codedDiagnostic } from "./diagnostics";
import { returnLocalizedDefaultStateVariableDefinition } from "./contentLocale";
import { BLANK_PLACEHOLDER } from "./embeddedMathInputs";
import { evaluateToNumber } from "./math";
import { MISSING_TEXT } from "./missing";

function returnScoredContainerAncestorDependency(...variableNames) {
    return {
        dependencyType: "ancestor",
        variableNames,
    };
}

/**
 * The number of submissions allowed once the host's `maxNumAttempts` flag is
 * taken into account: the smaller of the author's `maxNumAttempts` and the
 * flag.
 *
 * The flag means "no cap" when it is absent, `null` (what `Infinity` becomes
 * when flags travel as JSON, as they do into the iframe wrapper), `Infinity`,
 * or anything that is not a number or a numeric string. A numeric string is
 * accepted in case a host passes one (the standalone build turns its
 * `data-doenet-max-num-attempts` attribute into a number, but a `flags`
 * object reaches the core as given). A fractional cap is rounded down, and a
 * negative one (`-Infinity` included) counts as zero. An author's value that
 * is not a number sets no limit of its own, so a cap from the flag still
 * applies.
 *
 * @param {number} authorMaxNumAttempts - the author's `maxNumAttempts`
 * @param {unknown} flagMaxNumAttempts - the host's `maxNumAttempts` flag
 * @returns {number}
 */
export function effectiveMaxNumAttempts(
    authorMaxNumAttempts,
    flagMaxNumAttempts,
) {
    let cap = Infinity;
    if (typeof flagMaxNumAttempts === "number") {
        cap = flagMaxNumAttempts;
    } else if (
        typeof flagMaxNumAttempts === "string" &&
        flagMaxNumAttempts.trim() !== ""
    ) {
        cap = Number(flagMaxNumAttempts);
    }
    if (Number.isNaN(cap)) {
        cap = Infinity;
    }
    if (cap === Infinity) {
        return authorMaxNumAttempts;
    }
    cap = Math.max(0, Math.floor(cap));
    // An author's value that is not a number (`maxNumAttempts="x"`) sets no
    // limit, so the cap applies on its own.
    return Number.isNaN(authorMaxNumAttempts)
        ? cap
        : Math.min(authorMaxNumAttempts, cap);
}

/**
 * The author's `maxNumAttempts`, from the dependency `maxNumAttemptsAttr` on
 * the attribute component. Without the attribute it is the value a document
 * stored by changing `maxNumAttempts` (for example with `<updateValue>`), or
 * `Infinity`.
 *
 * @param {{ maxNumAttemptsAttr: { stateValues: { value: number } } | null }} dependencyValues
 * @param {{ maxNumAttempts?: number }} essentialValues
 * @returns {number}
 */
export function authorMaxNumAttempts(dependencyValues, essentialValues) {
    if (dependencyValues.maxNumAttemptsAttr) {
        return dependencyValues.maxNumAttemptsAttr.stateValues.value;
    }
    return essentialValues.maxNumAttempts ?? Infinity;
}

/**
 * The `inverseDefinition` of the public `maxNumAttempts`: a desired value
 * changes the author's limit, as it did when `maxNumAttempts` was the
 * attribute's own state variable. It goes to the attribute component when
 * the author set the attribute (and from there to a referenced `<number>`),
 * otherwise to the stored value. The host's flag still caps the result.
 *
 * A stored value is rounded to an integer, as the `<integer>` attribute
 * component rounds a value written to it, so the limit is a whole number
 * either way.
 */
export function invertMaxNumAttempts({
    desiredStateVariableValues,
    dependencyValues,
}) {
    const desiredValue = desiredStateVariableValues.maxNumAttempts;
    if (dependencyValues.maxNumAttemptsAttr) {
        return {
            success: true,
            instructions: [
                {
                    setDependency: "maxNumAttemptsAttr",
                    desiredValue,
                    variableIndex: 0,
                },
            ],
        };
    }
    return {
        success: true,
        instructions: [
            {
                setEssentialValue: "maxNumAttempts",
                value: Math.round(
                    typeof desiredValue?.evaluate_to_constant === "function"
                        ? evaluateToNumber(desiredValue)
                        : Number(desiredValue),
                ),
            },
        ],
    };
}

/**
 * Whether a math expression's tree carries nothing the reader typed.
 *
 * A whole expression that is the placeholder U+FF3F — what math-expressions
 * uses for a missing subexpression, and what an untouched math-flavored input
 * submits — is blank. One that is merely *partly* blank, `x + \uFF3F`, is
 * something the reader typed and is not.
 *
 * A `<matrixInput>` is the case that needs unwrapping: untouched, it submits a
 * matrix of placeholders rather than a bare one, and neither the dimensions
 * around them nor the tuples holding the rows are a response.
 *
 * @param {unknown} tree - a math-expression `tree`, or a subtree of one
 * @returns {boolean}
 */
function mathTreeIsBlank(tree) {
    if (tree === BLANK_PLACEHOLDER) {
        return true;
    }

    // ["matrix", ["tuple", nRows, nColumns], ["tuple", ...rows]], each row
    // itself a tuple of entries.
    if (Array.isArray(tree) && tree[0] === "matrix") {
        return matrixEntriesAreBlank(tree[2]);
    }

    return false;
}

/**
 * Whether every entry of a matrix's rows tuple — or of one such row — is the
 * blank placeholder. Anything that is not the tuple structure a matrix is built
 * from is not something this can call blank.
 *
 * @param {unknown} tuple - the rows of a matrix tree, or one of those rows
 * @returns {boolean}
 */
function matrixEntriesAreBlank(tuple) {
    return (
        Array.isArray(tuple) &&
        tuple[0] === "tuple" &&
        tuple
            .slice(1)
            .every(
                (entry) =>
                    entry === BLANK_PLACEHOLDER || matrixEntriesAreBlank(entry),
            )
    );
}

/**
 * Whether a single submitted response value carries nothing the reader typed.
 *
 * Pressing submit on an untouched input still records a response, so "was
 * something submitted?" and "did the reader respond?" are different questions.
 * The empty value differs by input: the math-flavored inputs submit a
 * math-expression built from the blank placeholder, a `<textInput>` an empty
 * string, and a `<choiceInput>` with nothing selected no response value at all.
 *
 * A `<booleanInput>` is the exception with no blank state of its own: untouched
 * it submits `false`, which is indistinguishable from the reader deliberately
 * leaving the box unchecked, so it counts as a response either way.
 *
 * @param {unknown} response - one entry of `submittedResponses`
 * @returns {boolean}
 */
function responseIsBlank(response) {
    if (response === null || response === undefined) {
        return true;
    }
    if (typeof response === "string") {
        // a missing text response is the blank `＿` (TYPES-2.2)
        return response.trim() === "" || response === MISSING_TEXT;
    }
    if (typeof response === "number") {
        return Number.isNaN(response);
    }
    if (Array.isArray(response)) {
        return response.every(responseIsBlank);
    }
    if (typeof response === "object" && "tree" in response) {
        return mathTreeIsBlank(response.tree);
    }
    return false;
}

/**
 * Whether a submission carried nothing the reader entered, either because there
 * were no response values at all or because every one of them is blank.
 *
 * Filling one input of several is entering something, so a single non-blank
 * value is enough. Note that an author can add values of their own to the
 * responses with `<considerAsResponses>` or `isResponse`; those count here like
 * any other, having been declared responses.
 *
 * @param {unknown[]} submittedResponses - the answer's `submittedResponses`
 * @returns {boolean}
 */
function submittedResponsesAreBlank(submittedResponses) {
    return submittedResponses.every(responseIsBlank);
}

export function returnStandardAnswerAttributes() {
    return {
        weight: {
            createComponentOfType: "number",
            createStateVariable: "weight",
            defaultValue: 1,
            public: true,
            groupName: "answer-grading",
            description:
                "Relative weight of this answer when aggregating credit across multiple answers.",
        },
        handGraded: {
            createPrimitiveOfType: "boolean",
            createStateVariable: "handGraded",
            defaultValue: false,
            public: true,
            groupName: "answer-grading",
            description:
                "Whether this answer is graded by hand rather than automatically.",
        },
        matchPartial: {
            createComponentOfType: "boolean",
            createStateVariable: "matchPartial",
            defaultValue: false,
            public: true,
            groupName: "answer-grading",
            description:
                "Whether to award partial credit when the response is partially correct.",
        },
        maxNumAttempts: {
            createComponentOfType: "integer",
            // No state variable of its own: the public `maxNumAttempts`
            // combines this attribute with the host's flag of the same name.
            defaultValue: Infinity,
            groupName: "answer-grading",
            description:
                "Maximum number of times the response can be submitted.",
        },
        showCorrectness: {
            createComponentOfType: "boolean",
            createStateVariable: "showCorrectnessPreliminary",
            defaultValue: true,
            groupName: "answer-grading",
            description:
                "Whether to display whether the submitted response is correct.",
        },
        colorCorrectness: {
            createComponentOfType: "boolean",
            createStateVariable: "colorCorrectnessPreliminary",
            defaultValue: true,
            groupName: "answer-grading",
            // The runtime stores the raw attribute value under
            // `colorCorrectnessPreliminary` so a derived `colorCorrectness`
            // state def can combine it with the ancestor's setting. That raw
            // variable is plumbing, so it is not public: the attribute stays
            // author-facing, and `$a.colorCorrectnessPreliminary` is not a
            // reference anyone can write. See #1089.
            description:
                "Whether to color-code the response based on its correctness.",
        },

        disableAfterCorrect: {
            createComponentOfType: "boolean",
            createStateVariable: "disableAfterCorrect",
            defaultValue: false,
            public: true,
            forRenderer: true,
            groupName: "answer-grading",
            description:
                "Whether to disable the answer after a fully correct response has been submitted.",
        },

        submitLabel: {
            createComponentOfType: "text",
            createStateVariable: "submitLabelPreLocalize",
            // The default is English here only so that authors see the words
            // in the schema; `returnSubmitLabelStateVariableDefinitions`
            // ignores this value when the attribute is unspecified and takes
            // the label from the document's own language instead, "Check
            // Work" when correctness is shown and "Submit Response" when it
            // isn't. An authored value is used in both cases, and never
            // translated (#349) — see the note there.
            defaultValue: "Check Work",
            groupName: "answer-grading",
            description:
                "Label for the submit button. Its default is “Check Work” when correctness is shown and “Submit Response” when it is not.",
        },

        displayDigitsForResponses: {
            createComponentOfType: "integer",
            createStateVariable: "displayDigitsForResponses",
            defaultValue: 10,
            public: true,
            groupName: "answer-grading",
            description:
                "Number of significant digits to display when rendering numeric responses.",
        },

        displayDigitsForCreditAchieved: {
            createComponentOfType: "integer",
            createStateVariable: "displayDigitsForCreditAchieved",
            defaultValue: 3,
            public: true,
            groupName: "answer-grading",
            description:
                "Number of significant digits to display for the credit achieved value.",
        },
    };
}

/**
 * `submitLabel`, with its default in the document's language: "Check Work"
 * when correctness is shown, "Submit Response" when it isn't. One label
 * (#349): an authored `submitLabel` is used whether or not
 * correctness is shown. (`submitLabelNoCorrectness` is retired; the parser
 * renames it to `submitLabel` with a deprecation warning.)
 *
 * Only the *default* is translated, as for every author-overridable label in
 * the worker (`returnLocalizedDefaultStateVariableDefinition`).
 *
 * Shared by `<answer>` and by every container with a section-wide check-work
 * button, which declare the same attribute from different tables
 * (`returnStandardAnswerAttributes` and `returnScoredSectionAttributes`) but
 * resolve it identically. Each has a `showCorrectness` state variable.
 *
 * @param button How the schema should name the button this labels — a section
 *   labels a section-wide one, an `<answer>` its own.
 * @param ownLocale Read the component's *own* `locale` as well as the
 *   enclosing document's. Only `<document>` has one; see
 *   `returnContentLocaleDependencies`.
 */
export function returnSubmitLabelStateVariableDefinitions({
    ownLocale = false,
    button = "the submit button",
} = {}) {
    const definition = returnLocalizedDefaultStateVariableDefinition({
        name: "submitLabel",
        translatedDefault: (t, dependencyValues) =>
            dependencyValues.showCorrectness === false
                ? t("answer-submit-label-no-correctness")
                : t("answer-submit-label"),
        description: `Label for ${button}: “Check Work” by default when correctness is shown, “Submit Response” when it is not.`,
        ownLocale,
        additionalDependencies: {
            showCorrectness: {
                dependencyType: "stateVariable",
                variableName: "showCorrectness",
            },
        },
    });
    return { submitLabel: definition };
}

// Note: depends on `creditAchievedIfSubmit` state variable
// and having the original `disabled` attribute be renamed to `disabledOriginal`.
export function returnStandardAnswerStateVariableDefinition() {
    const stateVariableDefinitions = {};

    Object.assign(
        stateVariableDefinitions,
        returnSubmitLabelStateVariableDefinitions(),
    );

    stateVariableDefinitions.showCorrectness = {
        description:
            "Whether correctness is shown for the submitted response, after combining the attribute with hand-grading, any enclosing section's setting, and the activity-wide flag.",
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
            handGraded: {
                dependencyType: "stateVariable",
                variableName: "handGraded",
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
            } else if (dependencyValues.handGraded) {
                showCorrectness = false;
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
            "Whether the response is color-coded by correctness, after combining the attribute with any enclosing section's setting and with whether correctness is shown at all.",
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

    stateVariableDefinitions.suppressCheckWork = {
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

    stateVariableDefinitions.displayDecimalsForCreditAchieved = {
        returnDependencies: () => ({}),
        definition: () => ({
            setValue: { displayDecimalsForCreditAchieved: -Infinity },
        }),
    };

    stateVariableDefinitions.creditAchieved = {
        description:
            "The fraction of credit achieved on the most recent submission (between 0 and 1).",
        defaultValue: 0,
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
        hasEssential: true,
        returnDependencies: () => ({}),
        definition: () => ({
            useEssentialOrDefaultValue: {
                creditAchieved: true,
            },
        }),
        inverseDefinition: function ({ desiredStateVariableValues }) {
            return {
                success: true,
                instructions: [
                    {
                        setEssentialValue: "creditAchieved",
                        value: desiredStateVariableValues.creditAchieved,
                    },
                ],
            };
        },
    };

    stateVariableDefinitions.responseHasBeenSubmitted = {
        description:
            "Whether a response has ever been submitted for this answer.",
        public: true,
        shadowingInstructions: {
            createComponentOfType: "boolean",
        },
        defaultValue: false,
        hasEssential: true,
        returnDependencies: () => ({}),
        definition: () => ({
            useEssentialOrDefaultValue: {
                responseHasBeenSubmitted: true,
            },
        }),
        inverseDefinition: function ({ desiredStateVariableValues }) {
            return {
                success: true,
                instructions: [
                    {
                        setEssentialValue: "responseHasBeenSubmitted",
                        value: desiredStateVariableValues.responseHasBeenSubmitted,
                    },
                ],
            };
        },
    };

    stateVariableDefinitions.creditAchievedForProgress = {
        description:
            "The credit this answer contributes when deciding whether the content around it has been completed, as a `<cascade>` does. Equal to `creditAchieved`, except that a hand-graded answer counts as fully correct once a non-blank response has been submitted.",
        stateVariablesDeterminingDependencies: ["handGraded"],
        returnDependencies({ stateValues }) {
            const dependencies = {
                handGraded: {
                    dependencyType: "stateVariable",
                    variableName: "handGraded",
                },
            };

            if (stateValues.handGraded) {
                // The submitted responses are worth resolving only for a
                // hand-graded answer. Every enclosing section aggregates this
                // variable to color its heading, so an unconditional dependency
                // would pull the whole response array of every answer in the
                // document into the initial render.
                dependencies.responseHasBeenSubmitted = {
                    dependencyType: "stateVariable",
                    variableName: "responseHasBeenSubmitted",
                };
                dependencies.submittedResponses = {
                    dependencyType: "stateVariable",
                    variableName: "submittedResponses",
                };
            } else {
                dependencies.creditAchieved = {
                    dependencyType: "stateVariable",
                    variableName: "creditAchieved",
                };
            }

            return dependencies;
        },
        definition({ dependencyValues }) {
            if (!dependencyValues.handGraded) {
                return {
                    setValue: {
                        creditAchievedForProgress:
                            dependencyValues.creditAchieved,
                    },
                };
            }

            // A hand-graded answer keeps `creditAchieved` at 0 until an
            // instructor grades it, which is well after the reader is done
            // with it. Progress therefore asks the only question that can be
            // answered here: did the reader actually respond?
            const responded =
                dependencyValues.responseHasBeenSubmitted &&
                !submittedResponsesAreBlank(
                    dependencyValues.submittedResponses,
                );

            return {
                setValue: { creditAchievedForProgress: responded ? 1 : 0 },
            };
        },
    };

    stateVariableDefinitions.autoSubmit = {
        returnDependencies: () => ({
            autoSubmit: {
                dependencyType: "flag",
                flagName: "autoSubmit",
            },
        }),
        definition({ dependencyValues }) {
            return {
                setValue: {
                    autoSubmit: Boolean(dependencyValues.autoSubmit),
                },
            };
        },
    };

    stateVariableDefinitions.creditAchievedDependencies = {
        shadowVariable: true,
        stateVariablesDeterminingDependencies: ["autoSubmit"],
        returnDependencies: ({ stateValues }) => ({
            currentCreditAchievedDependencies: {
                dependencyType: "recursiveDependencyValues",
                variableNames: ["creditAchievedIfSubmit"],
                includeImmediateValueWithValue: !stateValues.autoSubmit,
                includeRawValueWithImmediateValue: !stateValues.autoSubmit,
                includeOnlyEssentialValues: true,
                includeStateIds: true,
            },
        }),
        definition({ dependencyValues, componentIdx }) {
            // Use stringify from json-stringify-deterministic
            // so that the string will be the same
            // even if the object was built in a different order
            // (as can happen when reloading from a database)

            let diagnostics = [];

            let selfDependencies =
                dependencyValues.currentCreditAchievedDependencies.find(
                    (x) => x.componentIdx === componentIdx,
                );

            if (selfDependencies) {
                // look for a dependency on a submitted response
                if (
                    Object.keys(selfDependencies.stateValues).find(
                        (x) =>
                            x.substring(0, 17) === "submittedResponse" ||
                            x.startsWith("_submittedResponseField"),
                    )
                ) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0069",
                        }),
                    );
                }
            }

            // Each component is named by its `stateId`, the id saved state
            // is keyed by (SAVING-2.3), not by its index, which can differ each
            // time it is made (the Tier 3 note in saving.md): an answer made again from saved
            // state, after a reload or when its case is shown again, has
            // the same hash when what it depends on is unchanged (#2325).
            // Where it was built is left out too, as it says nothing of the
            // values.
            let stringified = stringify(
                dependencyValues.currentCreditAchievedDependencies.map(
                    (dep) => ({
                        id: dep.stateId ?? dep.componentIdx,
                        componentType: dep.componentType,
                        stateValues: dep.stateValues,
                    }),
                ),
                { replacer: serializedComponentsReplacer },
            );

            return {
                setValue: {
                    creditAchievedDependencies: Base64.stringify(
                        sha1(stringified),
                    ),
                },
                sendDiagnostics: diagnostics,
            };
        },
        markStale: () => ({ answerCreditPotentiallyChanged: true }),
    };

    stateVariableDefinitions.creditAchievedDependenciesAtSubmit = {
        defaultValue: null,
        hasEssential: true,
        returnDependencies: () => ({}),
        definition: () => ({
            useEssentialOrDefaultValue: {
                creditAchievedDependenciesAtSubmit: true,
            },
        }),
        inverseDefinition: function ({ desiredStateVariableValues }) {
            return {
                success: true,
                instructions: [
                    {
                        setEssentialValue: "creditAchievedDependenciesAtSubmit",
                        value: desiredStateVariableValues.creditAchievedDependenciesAtSubmit,
                    },
                ],
            };
        },
    };

    stateVariableDefinitions.justSubmitted = {
        description:
            "Whether the most recent submission for this answer has not yet been changed.",
        public: true,
        shadowingInstructions: {
            createComponentOfType: "boolean",
        },
        forRenderer: true,
        defaultValue: false,
        hasEssential: true,
        shadowVariable: true,
        returnDependencies: () => ({
            currentCreditAchievedDependencies: {
                dependencyType: "stateVariable",
                variableName: "creditAchievedDependencies",
            },
            creditAchievedDependenciesAtSubmit: {
                dependencyType: "stateVariable",
                variableName: "creditAchievedDependenciesAtSubmit",
            },
            disableAfterCorrect: {
                dependencyType: "stateVariable",
                variableName: "disableAfterCorrect",
            },
            hasBeenCorrect: {
                dependencyType: "stateVariable",
                variableName: "hasBeenCorrect",
            },
            withheld: {
                dependencyType: "stateVariable",
                variableName: "isInactiveCompositeReplacement",
            },
        }),
        definition: function ({
            dependencyValues,
            justRestoredAtLoad,
            initialAddPhase,
        }) {
            if (
                dependencyValues.disableAfterCorrect &&
                dependencyValues.hasBeenCorrect
            ) {
                return {
                    setValue: { justSubmitted: true },
                };
            }

            if (dependencyValues.withheld) {
                // Withheld from what is shown (a case not shown, an
                // iteration a repeat dropped), the answer keeps its state
                // (SAVING-1.1): what it reads there, such as a reference to
                // what is withheld with it, is not a change to its
                // responses, and being read from outside does not change it
                // (#2152, #2174). Once shown, it is compared again.
                return {
                    useEssentialOrDefaultValue: { justSubmitted: true },
                };
            }

            let foundChange =
                dependencyValues.creditAchievedDependenciesAtSubmit !==
                dependencyValues.currentCreditAchievedDependencies;

            // A saved value is trusted only as the document loads. An answer
            // made later from saved state (when its case is shown again, or
            // shown for the first time since a reload) is compared with what
            // was submitted, which may have changed while it was withheld
            // (#2325). The hash names components by `stateId`, so it is the
            // same when nothing changed.
            if (foundChange && !(justRestoredAtLoad || initialAddPhase)) {
                return {
                    setValue: { justSubmitted: false },
                    setEssentialValue: { justSubmitted: false },
                };
            } else {
                return {
                    useEssentialOrDefaultValue: { justSubmitted: true },
                };
            }
        },
        inverseDefinition({ desiredStateVariableValues }) {
            return {
                success: true,
                instructions: [
                    {
                        setEssentialValue: "justSubmitted",
                        value: desiredStateVariableValues.justSubmitted,
                    },
                ],
            };
        },
    };

    stateVariableDefinitions.numSubmissions = {
        description: "Total number of times a response has been submitted.",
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

    stateVariableDefinitions.numIncorrectSubmissions = {
        defaultValue: 0,
        hasEssential: true,
        forRenderer: true,
        returnDependencies: () => ({}),
        definition: () => ({
            useEssentialOrDefaultValue: {
                numIncorrectSubmissions: true,
            },
        }),
        inverseDefinition: ({ desiredStateVariableValues }) => ({
            success: true,
            instructions: [
                {
                    setEssentialValue: "numIncorrectSubmissions",
                    value: desiredStateVariableValues.numIncorrectSubmissions,
                },
            ],
        }),
    };

    stateVariableDefinitions.maxNumAttempts = {
        description:
            "Maximum number of times the response can be submitted: the smaller of the `maxNumAttempts` attribute and any limit the hosting page sets.",
        public: true,
        groupName: "answer-grading",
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
            // A cap on submissions the host sets for every answer, without
            // editing the document; the author's value still wins when it is
            // smaller.
            flagMaxNumAttempts: {
                dependencyType: "flag",
                flagName: "maxNumAttempts",
            },
        }),
        definition({ dependencyValues, essentialValues }) {
            return {
                setValue: {
                    maxNumAttempts: effectiveMaxNumAttempts(
                        authorMaxNumAttempts(dependencyValues, essentialValues),
                        dependencyValues.flagMaxNumAttempts,
                    ),
                },
            };
        },
        inverseDefinition: invertMaxNumAttempts,
    };

    stateVariableDefinitions.numAttemptsLeft = {
        description:
            "Remaining number of submission attempts before the maximum is reached.",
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
            ancestorSuppressingAnswerSubmitButtons:
                returnScoredContainerAncestorDependency(
                    "suppressAnswerSubmitButtons",
                    "numAttemptsLeft",
                ),
            // Whether the author set `maxNumAttempts`, for the
            // ignored-`maxNumAttempts` warning, which it targets at the
            // attribute itself rather than the whole `<answer>`.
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
                insideSectionWideCheckWork
            ) {
                sendDiagnostics.push(
                    codedDiagnostic({
                        type: "warning",
                        code: "doenet-w0070",
                        position: dependencyValues.maxNumAttemptsAttr?.position,
                    }),
                );
            }

            // Inside a section-wide check work, the answer's own
            // `maxNumAttempts` (and so the host's flag of that name) is ignored:
            // the enclosing container controls the number of attempts. Report
            // that container's remaining attempts so the public
            // `numAttemptsLeft` is accurate. This matches how a
            // `maxNumAttempts` on a nested `sectionWideCheckWork` container is
            // ignored.
            const numAttemptsLeft = insideSectionWideCheckWork
                ? dependencyValues.ancestorSuppressingAnswerSubmitButtons
                      .stateValues.numAttemptsLeft
                : Math.max(
                      0,
                      dependencyValues.maxNumAttempts -
                          dependencyValues.numSubmissions,
                  );

            return {
                setValue: { numAttemptsLeft },
                sendDiagnostics,
            };
        },
    };

    stateVariableDefinitions.hasBeenCorrect = {
        defaultValue: false,
        hasEssential: true,
        shadowVariable: true,
        forRenderer: true,
        returnDependencies: () => ({
            creditAchieved: {
                dependencyType: "stateVariable",
                variableName: "creditAchieved",
            },
            nextCreditFactor: {
                dependencyType: "stateVariable",
                variableName: "nextCreditFactor",
                variablesOptional: true,
            },
        }),
        definition({ dependencyValues }) {
            const creditAchieved = dependencyValues.creditAchieved;
            if (
                creditAchieved === 1 ||
                (creditAchieved > 0 &&
                    creditAchieved === dependencyValues.nextCreditFactor)
            ) {
                return {
                    setValue: { hasBeenCorrect: true },
                    setEssentialValue: { hasBeenCorrect: true },
                };
            }

            return {
                useEssentialOrDefaultValue: {
                    hasBeenCorrect: true,
                },
            };
        },
    };

    stateVariableDefinitions.disabled = {
        description:
            "Whether this answer is disabled and is no longer accepting submissions.",
        public: true,
        shadowingInstructions: {
            createComponentOfType: "boolean",
        },
        forRenderer: true,
        stateVariablesDeterminingDependencies: ["disableAfterCorrect"],
        returnDependencies({ stateValues }) {
            let dependencies = {
                disabledOriginal: {
                    dependencyType: "stateVariable",
                    variableName: "disabledOriginal",
                },
                numAttemptsLeft: {
                    dependencyType: "stateVariable",
                    variableName: "numAttemptsLeft",
                },
                disableAfterCorrect: {
                    dependencyType: "stateVariable",
                    variableName: "disableAfterCorrect",
                },
            };

            if (stateValues.disableAfterCorrect) {
                dependencies.hasBeenCorrect = {
                    dependencyType: "stateVariable",
                    variableName: "hasBeenCorrect",
                };
            }

            return dependencies;
        },
        definition({ dependencyValues }) {
            let disabled =
                dependencyValues.disabledOriginal ||
                dependencyValues.numAttemptsLeft < 1 ||
                (dependencyValues.disableAfterCorrect &&
                    dependencyValues.hasBeenCorrect);

            return { setValue: { disabled } };
        },
    };

    stateVariableDefinitions.disabledFromCorrect = {
        description:
            "Whether this answer is disabled specifically because it was answered correctly with disableAfterCorrect.",
        public: true,
        shadowingInstructions: {
            createComponentOfType: "boolean",
        },
        forRenderer: true,
        returnDependencies: () => ({
            disabled: {
                dependencyType: "stateVariable",
                variableName: "disabled",
            },
            disabledOriginal: {
                dependencyType: "stateVariable",
                variableName: "disabledOriginal",
            },
            numAttemptsLeft: {
                dependencyType: "stateVariable",
                variableName: "numAttemptsLeft",
            },
            disableAfterCorrect: {
                dependencyType: "stateVariable",
                variableName: "disableAfterCorrect",
            },
            hasBeenCorrect: {
                dependencyType: "stateVariable",
                variableName: "hasBeenCorrect",
            },
        }),
        definition({ dependencyValues }) {
            const disabledFromCorrect = Boolean(
                dependencyValues.disabled &&
                dependencyValues.disableAfterCorrect &&
                dependencyValues.hasBeenCorrect &&
                !dependencyValues.disabledOriginal &&
                !(dependencyValues.numAttemptsLeft < 1),
            );

            return { setValue: { disabledFromCorrect } };
        },
    };

    stateVariableDefinitions.inComponentNumber = {
        returnDependencies: () => ({
            documentAncestor: {
                dependencyType: "ancestor",
                componentType: "document",
                variableNames: ["componentNumberByAnswerName"],
            },
        }),
        definition({ dependencyValues, componentIdx }) {
            return {
                setValue: {
                    inComponentNumber:
                        dependencyValues.documentAncestor.stateValues
                            .componentNumberByAnswerName[componentIdx],
                },
            };
        },
    };

    return stateVariableDefinitions;
}

/**
 * The attribute and state variable for the `credit` of an `<award>` or a
 * `<choice>`.
 *
 * The attribute is stored in `creditPrelim`; the public `credit` is that value
 * clamped to [0, 1], with a non-finite value counting as 0. So `$aw.credit`
 * reports the credit the component can actually grant, and every reader of
 * `credit` gets the capped value.
 *
 * @param {object} args
 * @param {number} args.defaultValue - the credit when the attribute is omitted
 * @param {string} args.componentDescription - what the credit is granted for,
 *   completing "Fraction of credit (0 to 1) granted when ..."
 */
export function returnCreditAttributeAndStateVariableDefinition({
    defaultValue,
    componentDescription,
}) {
    const description = `Fraction of credit (0 to 1) granted when ${componentDescription}. A value above 1 counts as 1, and a negative or non-numeric value as 0.`;

    const attribute = {
        createComponentOfType: "number",
        createStateVariable: "creditPrelim",
        defaultValue,
        attributesForCreatedComponent: { convertBoolean: "true" },
        description,
    };

    const stateVariableDefinition = {
        public: true,
        shadowingInstructions: {
            createComponentOfType: "number",
        },
        description,
        returnDependencies: () => ({
            creditPrelim: {
                dependencyType: "stateVariable",
                variableName: "creditPrelim",
            },
        }),
        definition({ dependencyValues }) {
            const credit = dependencyValues.creditPrelim;
            return {
                setValue: {
                    credit: Number.isFinite(credit)
                        ? Math.max(0, Math.min(1, credit))
                        : 0,
                },
            };
        },
        inverseDefinition({ desiredStateVariableValues }) {
            // With no `credit` attribute, `creditPrelim` is stored as given,
            // so convert to a number here: a math value (the default `type`
            // of `<updateValue>`), a boolean (true is full credit, as with
            // `credit="true"`) or a text value would otherwise read as 0.
            let desiredValue = desiredStateVariableValues.credit;
            if (typeof desiredValue?.evaluate_to_constant === "function") {
                desiredValue = evaluateToNumber(desiredValue);
            } else {
                desiredValue = Number(desiredValue);
            }
            return {
                success: true,
                instructions: [
                    {
                        setDependency: "creditPrelim",
                        desiredValue,
                    },
                ],
            };
        },
    };

    return { attribute, stateVariableDefinition };
}

export function returnSimplifyExpandOnCompareWarning() {
    const stateVariableDefinitions = {};

    stateVariableDefinitions.simplifyExpandOnCompareWarning = {
        returnDependencies: () => ({
            expandOnCompareAttr: {
                dependencyType: "attributeComponent",
                attributeName: "expandOnCompare",
            },
            simplifyOnCompareAttr: {
                dependencyType: "attributeComponent",
                attributeName: "simplifyOnCompare",
            },
            symbolicEquality: {
                dependencyType: "stateVariable",
                variableName: "symbolicEquality",
            },
        }),
        definition({ dependencyValues }) {
            const sendDiagnostics = [];
            if (!dependencyValues.symbolicEquality) {
                const attributesSpecified = [];

                if (dependencyValues.expandOnCompareAttr !== null) {
                    attributesSpecified.push("expandOnCompare");
                }

                if (dependencyValues.simplifyOnCompareAttr !== null) {
                    attributesSpecified.push("simplifyOnCompare");
                }

                if (attributesSpecified.length > 0) {
                    sendDiagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0071",
                            args: { attributes: attributesSpecified },
                        }),
                    );
                }
            }

            return {
                sendDiagnostics,
                setValue: {
                    simplifyExpandOnCompareWarning: null,
                },
            };
        },
    };

    return stateVariableDefinitions;
}

/**
 * Walk a serialized-component tree and stamp each answer (and any
 * `_blockScoredComponent` descendant) with a sequential `answerNumber`
 * starting from `numSoFar + 1`. Answers and block-scored components
 * are leaves for the purpose of numbering: their children are not
 * descended into.
 *
 * Returns the running count so recursive calls can resume.
 */
export function numberAnswers(components, componentInfoObjects, numSoFar = 0) {
    let count = numSoFar;

    for (let comp of components) {
        if (
            comp.componentType === "answer" ||
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: comp.componentType,
                baseComponentType: "_blockScoredComponent",
            })
        ) {
            count++;
            comp.answerNumber = count;
        } else if (comp.children) {
            const result = numberAnswers(
                comp.children,
                componentInfoObjects,
                count,
            );
            count = result.count;
        }
    }

    return { count };
}

/**
 * The attempt counts reported in the result of a "submitted" event, so a host
 * can count and cap attempts without reading the document.
 *
 * - `numSubmissions`: the submissions so far, including this one.
 * - `maxNumAttempts`: the component's `maxNumAttempts` state variable, or
 *   `null` if unlimited: the author's limit, lowered by the host's
 *   `maxNumAttempts` flag where the flag applies.
 * - `numAttemptsLeft`: the attempts left after this submission, or `null` if
 *   unlimited. Computed from `numAttemptsLeftBefore`, the component's
 *   `numAttemptsLeft` read before the submission, so for an answer inside a
 *   section-wide check work it is the container's count, as the answer's own
 *   `numAttemptsLeft` is.
 *
 * `usesAttempt` says whether this submission uses up one of the attempts that
 * `numAttemptsLeftBefore` counts. It is false when that count belongs to an
 * enclosing section-wide check work and this submission does not count against
 * it: an answer or pretzel submitted on its own inside one (a pretzel's own
 * button, auto-submit, or a direct action), or a container nested inside one.
 * Then the count is unchanged.
 */
export function attemptCountsForEvent({
    numSubmissions,
    maxNumAttempts,
    numAttemptsLeftBefore,
    usesAttempt = true,
}) {
    const numAttemptsLeft = numAttemptsLeftBefore - (usesAttempt ? 1 : 0);
    return {
        numSubmissions,
        maxNumAttempts: Number.isFinite(maxNumAttempts) ? maxNumAttempts : null,
        numAttemptsLeft: Number.isFinite(numAttemptsLeft)
            ? numAttemptsLeft
            : null,
    };
}

/**
 * The state variables through which a scored block component — a
 * `<pretzel>`, a `<matching>` — remembers what was last submitted:
 * `numSubmittedResponses`, and `submittedResponses` sized by it. Both are
 * essential and are set only by `submitScoredComponentResponses`. Also
 * `insideSectionWideCheckWork`, which that function reads for the attempt
 * counts it reports.
 *
 * `responseComponentType` is the type a reference such as
 * `$p.submittedResponse1` creates, and `missingValue` fills an entry that
 * has never been submitted.
 */
export function returnSubmittedResponsesStateVariableDefinitions({
    responseComponentType,
    missingValue,
    descriptions = {
        numSubmittedResponses: "The number of responses submitted.",
        submittedResponses: "The most recently submitted responses.",
    },
}) {
    const stateVariableDefinitions = {};

    stateVariableDefinitions.numSubmittedResponses = {
        description: descriptions.numSubmittedResponses,
        public: true,
        shadowingInstructions: {
            createComponentOfType: "number",
        },
        hasEssential: true,
        defaultValue: 0,
        returnDependencies: () => ({}),
        definition: () => ({
            useEssentialOrDefaultValue: {
                numSubmittedResponses: true,
            },
        }),
        inverseDefinition({ desiredStateVariableValues }) {
            return {
                success: true,
                instructions: [
                    {
                        setEssentialValue: "numSubmittedResponses",
                        value: desiredStateVariableValues.numSubmittedResponses,
                    },
                ],
            };
        },
    };

    stateVariableDefinitions.submittedResponses = {
        description: descriptions.submittedResponses,
        public: true,
        shadowingInstructions: {
            createComponentOfType: responseComponentType,
        },
        isArray: true,
        allowExtraArrayKeysInInverse: true,
        entryPrefixes: ["submittedResponse"],
        defaultValueByArrayKey: () => missingValue,
        hasEssential: true,
        inverseShadowToSetEntireArray: true,
        doNotCombineInverseArrayInstructions: true,
        returnArraySizeDependencies: () => ({
            numSubmittedResponses: {
                dependencyType: "stateVariable",
                variableName: "numSubmittedResponses",
            },
        }),
        returnArraySize({ dependencyValues }) {
            return [dependencyValues.numSubmittedResponses];
        },
        returnArrayDependenciesByKey() {
            const globalDependencies = {
                numSubmittedResponses: {
                    dependencyType: "stateVariable",
                    variableName: "numSubmittedResponses",
                },
            };
            return { globalDependencies };
        },
        arrayDefinitionByKey({ globalDependencyValues }) {
            const essentialSubmittedResponses = {};

            for (
                let ind = 0;
                ind < globalDependencyValues.numSubmittedResponses;
                ind++
            ) {
                // this function doesn't change the values once they set for the first time
                // (The values will just be changed using the inverse function)
                essentialSubmittedResponses[ind] = true;
            }

            return {
                useEssentialOrDefaultValue: {
                    submittedResponses: essentialSubmittedResponses,
                },
            };
        },
        inverseArrayDefinitionByKey: function ({
            desiredStateVariableValues,
            initialChange,
        }) {
            if (!initialChange) {
                return { success: false };
            }

            return {
                success: true,
                instructions: [
                    {
                        setDependency: "numSubmittedResponses",
                        desiredValue:
                            desiredStateVariableValues.submittedResponses
                                .length,
                    },
                    {
                        setEssentialValue: "submittedResponses",
                        value: [
                            ...desiredStateVariableValues.submittedResponses,
                        ],
                    },
                ],
            };
        },
    };

    // Whether an enclosing section-wide check work supplies this component's
    // `numAttemptsLeft`, by the same test the standard `numAttemptsLeft`
    // uses. Read only by `submitScoredComponentResponses`, for the event's
    // attempt count.
    stateVariableDefinitions.insideSectionWideCheckWork = {
        returnDependencies: () => ({
            ancestorSuppressingAnswerSubmitButtons: {
                dependencyType: "ancestor",
                variableNames: [
                    "suppressAnswerSubmitButtons",
                    "numAttemptsLeft",
                ],
            },
        }),
        definition({ dependencyValues }) {
            return {
                setValue: {
                    insideSectionWideCheckWork: Boolean(
                        dependencyValues.ancestorSuppressingAnswerSubmitButtons
                            ?.stateValues.suppressAnswerSubmitButtons,
                    ),
                },
            };
        },
    };

    return stateVariableDefinitions;
}

/**
 * Submit the current responses of a scored block component: record the
 * credit, the responses and the submission counters, log the submission,
 * and trigger any chained actions. The component supplies
 * `currentResponses`, `creditAchievedIfSubmit` and the standard answer
 * state variables; `describeResponse` turns one response into the text a
 * grader sees.
 */
export async function submitScoredComponentResponses({
    component,
    responseComponentType,
    describeResponse = (response) => String(response),
    actionId,
    sourceInformation = {},
    skipRendererUpdate = false,
    // Set by `submitAllAnswers` when the container submitting this component
    // counts the submission against the section-wide attempts.
    usesContainerAttempt = false,
}) {
    const numAttemptsLeft = await component.stateValues.numAttemptsLeft;
    if (numAttemptsLeft < 1) {
        return;
    }

    const disabled = await component.stateValues.disabled;
    if (disabled) {
        return;
    }

    const componentIdx = component.componentIdx;

    const creditAchieved = (await component.stateValues.handGraded)
        ? 0
        : await component.stateValues.creditAchievedIfSubmit;

    // request to update credit
    const instructions = [
        {
            updateType: "updateValue",
            componentIdx,
            stateVariable: "creditAchieved",
            value: creditAchieved,
        },
        {
            updateType: "updateValue",
            componentIdx,
            stateVariable: "responseHasBeenSubmitted",
            value: true,
        },
    ];

    // add submitted responses to instruction for answer
    const currentResponses = await component.stateValues.currentResponses;

    instructions.push({
        updateType: "updateValue",
        componentIdx,
        stateVariable: "submittedResponses",
        value: currentResponses,
    });

    instructions.push({
        updateType: "updateValue",
        componentIdx,
        stateVariable: "justSubmitted",
        value: true,
    });

    instructions.push({
        updateType: "updateValue",
        componentIdx,
        stateVariable: "creditAchievedDependenciesAtSubmit",
        value: await component.stateValues.creditAchievedDependencies,
    });

    const numSubmissions = (await component.stateValues.numSubmissions) + 1;
    instructions.push({
        updateType: "updateValue",
        componentIdx,
        stateVariable: "numSubmissions",
        value: numSubmissions,
    });

    if (creditAchieved < 1) {
        instructions.push({
            updateType: "updateValue",
            componentIdx,
            stateVariable: "numIncorrectSubmissions",
            value: (await component.stateValues.numIncorrectSubmissions) + 1,
        });
    }

    const responseText = currentResponses.map(describeResponse);

    instructions.push({
        updateType: "recordItemSubmission",
        componentNumber: await component.stateValues.inComponentNumber,
        submittedComponent: componentIdx,
        response: currentResponses,
        responseText,
        creditAchieved,
    });

    await component.coreFunctions.performUpdate({
        updateInstructions: instructions,
        actionId,
        sourceInformation,
        skipRendererUpdate: true,
        event: {
            verb: "submitted",
            object: {
                componentIdx,
                componentType: component.componentType,
                answerNumber: component.answerNumber,
                rootName: component.rootName,
            },
            result: {
                response: currentResponses,
                responseText,
                componentTypes: Array(currentResponses.length).fill(
                    responseComponentType,
                ),
                creditAchieved,
                ...attemptCountsForEvent({
                    numSubmissions,
                    maxNumAttempts: await component.stateValues.maxNumAttempts,
                    numAttemptsLeftBefore: numAttemptsLeft,
                    // Inside a section-wide check work, `numAttemptsLeft` is
                    // the container's, used up only when the container
                    // submits this component.
                    usesAttempt:
                        !(await component.stateValues
                            .insideSectionWideCheckWork) ||
                        usesContainerAttempt,
                }),
            },
        },
    });

    return await component.coreFunctions.triggerChainedActions({
        componentIdx,
        actionId,
        sourceInformation,
        skipRendererUpdate,
    });
}
