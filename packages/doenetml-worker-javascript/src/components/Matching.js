import BlockScoredComponent from "./abstract/BlockScoredComponent";
import { enumerateCombinations } from "@doenet/utils";
import { setUpVariantSeedAndRng } from "../utils/variants";
import { codedDiagnostic } from "../utils/diagnostics";
import {
    returnLabelAttributes,
    returnLabelStateVariableDefinitions,
} from "../utils/label";
import { returnLocalizedDefaultStateVariableDefinition } from "../utils/contentLocale";
import {
    returnSubmittedResponsesStateVariableDefinitions,
    submitScoredComponentResponses,
} from "../utils/answer";
import { permutationAtIndex, shufflesOrder } from "../utils/permutations";

/**
 * Compute the credit for a set of matches.
 *
 * `matched` and `correct` are arrays with one entry per premise, each entry
 * an array of the (authored, 1-based) response indices the premise is
 * matched to or should be matched to. A premise scores the overlap of the
 * two sets, |matched ∩ correct| / |matched ∪ correct|, which is 1 when both
 * are empty: a distractor premise left unmatched is correct. With one match
 * per premise this is simply right or wrong.
 *
 * With `matchPartial` the credit is the mean score; without it, 1 only when
 * every premise is fully right.
 */
export function calculateMatchingCredit({ matched, correct, matchPartial }) {
    if (correct.length === 0) {
        return 0;
    }

    const scores = correct.map((correctForPremise, ind) => {
        const correctSet = new Set(correctForPremise);
        const matchedSet = new Set(matched[ind] ?? []);
        const union = new Set([...correctSet, ...matchedSet]);
        if (union.size === 0) {
            return 1;
        }
        let numBoth = 0;
        for (const r of matchedSet) {
            if (correctSet.has(r)) {
                numBoth++;
            }
        }
        return numBoth / union.size;
    });

    if (!matchPartial) {
        return scores.every((s) => s === 1) ? 1 : 0;
    }
    return scores.reduce((a, b) => a + b, 0) / scores.length;
}

function factorial(n) {
    let result = 1;
    for (let i = 2; i <= n; i++) {
        result *= i;
    }
    return result;
}

/**
 * The authored index of the item at display slot `slot` of `order`, or
 * `undefined` for a slot that is not a whole number in range.
 */
function slotToIndex(slot, order) {
    if (!Number.isInteger(slot) || slot < 1 || slot > order.length) {
        return undefined;
    }
    return order[slot - 1];
}

export default class Matching extends BlockScoredComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
            submitAnswer: this.submitAnswer.bind(this),
            setMatch: this.setMatch.bind(this),
            clearMatches: this.clearMatches.bind(this),
        });
    }

    static componentType = "matching";

    // Content, one type with all content (COLL-4, D46; `utils/componentKinds.ts`).

    static isContent = true;

    static componentDocs = {
        summary:
            "A matching problem: the reader matches each `<premise>` to one or more `<response>`s, some of which may be distractors",
    };
    static renderChildren = true;

    static createsVariants = true;

    // A `<match>` is a composite, expanded into its premises and response,
    // so it has no child group; tell the schema it is allowed here.
    static additionalSchemaChildren = ["match"];

    static createAttributesObject() {
        const attributes = super.createAttributesObject();

        Object.assign(attributes, returnLabelAttributes());

        // Unlike an `<answer>`, a matching problem gives partial credit
        // unless told otherwise: one credit share per premise.
        attributes.matchPartial = {
            ...attributes.matchPartial,
            defaultValue: true,
            description:
                "Whether to give partial credit, one share per premise. When false, credit is given only when every premise is matched correctly.",
        };

        attributes.shuffleOrder = {
            createPrimitiveOfType: "boolean",
            createStateVariable: "shuffleOrder",
            defaultValue: true,
            public: true,
            highlighted: true,
            description:
                "Whether the premises and the responses are each displayed in an order randomized per variant. When false they appear in the order written.",
        };

        attributes.allowMultipleMatches = {
            createPrimitiveOfType: "boolean",
            createStateVariable: "allowMultipleMatches",
            defaultValue: false,
            forRenderer: true,
            public: true,
            highlighted: true,
            description:
                "Whether a premise may be matched to more than one response.",
        };

        // The two column headings land on `…PreLocalize` state variables and
        // are re-taken below, where an unspecified attribute is replaced by
        // the default in the document's language.
        attributes.premisesLabel = {
            createComponentOfType: "text",
            createStateVariable: "premisesLabelPreLocalize",
            defaultValue: "Items",
            highlighted: true,
            description: "Heading of the column of premises.",
        };
        attributes.responsesLabel = {
            createComponentOfType: "text",
            createStateVariable: "responsesLabelPreLocalize",
            defaultValue: "Matches",
            highlighted: true,
            description: "Heading of the column of responses.",
        };

        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "labels",
                componentTypes: ["label"],
            },
            {
                group: "shortDescriptions",
                componentTypes: ["shortDescription"],
            },
            {
                group: "descriptions",
                componentTypes: ["description"],
            },
            {
                group: "premises",
                componentTypes: ["premise"],
            },
            {
                group: "responses",
                componentTypes: ["response"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnLabelStateVariableDefinitions(),
        );

        Object.assign(stateVariableDefinitions, {
            premisesLabel: returnLocalizedDefaultStateVariableDefinition({
                name: "premisesLabel",
                translatedDefault: (t) => t("matching-premises-label"),
                description: "Heading of the column of premises.",
            }),
            responsesLabel: returnLocalizedDefaultStateVariableDefinition({
                name: "responsesLabel",
                translatedDefault: (t) => t("matching-responses-label"),
                description: "Heading of the column of responses.",
            }),
        });

        Object.assign(
            stateVariableDefinitions,
            returnSubmittedResponsesStateVariableDefinitions({
                responseComponentType: "text",
                missingValue: "",
                descriptions: {
                    numSubmittedResponses:
                        "The number of premises in the most recent submission.",
                    submittedResponses:
                        "For each premise, in the order written, the text of the responses it was matched to in the most recent submission.",
                },
            }),
        );

        stateVariableDefinitions.shortDescription = {
            description:
                "A short accessibility description of this component; it is read by screen readers but not rendered visually.",
            forRenderer: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                shortDescriptionChild: {
                    dependencyType: "child",
                    childGroups: ["shortDescriptions"],
                    variableNames: ["text"],
                },
                label: {
                    dependencyType: "stateVariable",
                    variableName: "label",
                },
            }),
            definition({ dependencyValues }) {
                let shortDescription = "";
                const diagnostics = [];

                if (dependencyValues.shortDescriptionChild.length > 0) {
                    const shortDescriptionChild =
                        dependencyValues.shortDescriptionChild[
                            dependencyValues.shortDescriptionChild.length - 1
                        ];
                    shortDescription =
                        shortDescriptionChild.stateValues.text.trim();
                }

                // The reader operates real controls, so the problem must be
                // named for a screen reader.
                if (shortDescription === "" && !dependencyValues.label) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "accessibility",
                            level: 1,
                            code: "doenet-a0003",
                            args: { component: "matching" },
                        }),
                    );
                }

                return {
                    setValue: { shortDescription },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.childIndicesToRender = {
            additionalStateVariablesDefined: [
                { variableName: "premiseChildIndices" },
                { variableName: "responseChildIndices" },
                { variableName: "descriptionChildInd", forRenderer: true },
            ],
            returnDependencies: () => ({
                allChildren: {
                    dependencyType: "child",
                    includeAllChildren: true,
                },
            }),
            definition({ dependencyValues }) {
                const types = dependencyValues.allChildren.map(
                    (child) => child.componentType,
                );
                const descriptionChildInd = types.lastIndexOf("description");
                const premiseChildIndices = types.flatMap((type, ind) =>
                    type === "premise" ? [ind] : [],
                );
                const responseChildIndices = types.flatMap((type, ind) =>
                    type === "response" ? [ind] : [],
                );

                const childIndicesToRender = [
                    ...premiseChildIndices,
                    ...responseChildIndices,
                ];
                if (descriptionChildInd !== -1) {
                    childIndicesToRender.push(descriptionChildInd);
                }

                return {
                    setValue: {
                        childIndicesToRender,
                        premiseChildIndices,
                        responseChildIndices,
                        descriptionChildInd,
                    },
                };
            },
            markStale: () => ({ updateRenderedChildren: true }),
        };

        // `forRenderer` so their warnings reach the author when the document
        // loads rather than on the first submission.
        stateVariableDefinitions.numPremises = {
            description: "The number of `<premise>` children.",
            public: true,
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({
                premiseChildren: {
                    dependencyType: "child",
                    childGroups: ["premises"],
                },
            }),
            definition({ dependencyValues }) {
                const numPremises = dependencyValues.premiseChildren.length;
                const diagnostics = [];
                if (numPremises === 0) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0227",
                        }),
                    );
                }
                return {
                    setValue: { numPremises },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.numResponses = {
            description: "The number of `<response>` children.",
            public: true,
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({
                responseChildren: {
                    dependencyType: "child",
                    childGroups: ["responses"],
                },
            }),
            definition({ dependencyValues }) {
                const numResponses = dependencyValues.responseChildren.length;
                const diagnostics = [];
                if (numResponses === 0) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0228",
                        }),
                    );
                }
                return {
                    setValue: { numResponses },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        // A hidden item takes no part: it is not shown, cannot be matched,
        // and is not expected in any match.
        stateVariableDefinitions.itemInfo = {
            additionalStateVariablesDefined: [
                { variableName: "activePremiseIndices" },
                { variableName: "activeResponseIndices" },
                { variableName: "premiseTexts" },
                { variableName: "responseTexts" },
            ],
            returnDependencies: () => ({
                premiseChildren: {
                    dependencyType: "child",
                    childGroups: ["premises"],
                    variableNames: ["hidden", "text"],
                },
                responseChildren: {
                    dependencyType: "child",
                    childGroups: ["responses"],
                    variableNames: ["hidden", "text"],
                },
            }),
            definition({ dependencyValues }) {
                const active = (items) =>
                    items.flatMap((item, ind) =>
                        item.stateValues.hidden ? [] : [ind + 1],
                    );
                return {
                    setValue: {
                        itemInfo: null,
                        activePremiseIndices: active(
                            dependencyValues.premiseChildren,
                        ),
                        activeResponseIndices: active(
                            dependencyValues.responseChildren,
                        ),
                        premiseTexts: dependencyValues.premiseChildren.map(
                            (item) => item.stateValues.text,
                        ),
                        responseTexts: dependencyValues.responseChildren.map(
                            (item) => item.stateValues.text,
                        ),
                    },
                };
            },
        };

        stateVariableDefinitions.correctMatches = {
            description:
                "For each premise, in the order written, the indices (counting from 1, in the order written) of the responses that are its correct matches.",
            returnDependencies: () => ({
                premiseChildren: {
                    dependencyType: "child",
                    childGroups: ["premises"],
                    variableNames: [
                        "matchGroup",
                        "matchesComponentIndices",
                        "hidden",
                    ],
                },
                responseChildren: {
                    dependencyType: "child",
                    childGroups: ["responses"],
                    variableNames: ["matchGroup", "hidden"],
                },
                allowMultipleMatches: {
                    dependencyType: "stateVariable",
                    variableName: "allowMultipleMatches",
                },
            }),
            definition({ dependencyValues }) {
                const diagnostics = [];
                const responses = dependencyValues.responseChildren;
                const responseIndexByComponentIdx = new Map(
                    responses.map((r, ind) => [r.componentIdx, ind + 1]),
                );
                let warnedReference = false;
                let warnedMultiple = false;

                const correctMatches = dependencyValues.premiseChildren.map(
                    (premise) => {
                        if (premise.stateValues.hidden) {
                            return [];
                        }
                        const correct = [];
                        const group = premise.stateValues.matchGroup;
                        if (group !== null && group !== undefined) {
                            responses.forEach((r, ind) => {
                                if (r.stateValues.matchGroup === group) {
                                    correct.push(ind + 1);
                                }
                            });
                        }
                        for (const componentIdx of premise.stateValues
                            .matchesComponentIndices) {
                            const ind =
                                responseIndexByComponentIdx.get(componentIdx);
                            if (ind === undefined) {
                                if (!warnedReference) {
                                    diagnostics.push(
                                        codedDiagnostic({
                                            type: "warning",
                                            code: "doenet-w0229",
                                        }),
                                    );
                                    warnedReference = true;
                                }
                            } else if (!correct.includes(ind)) {
                                correct.push(ind);
                            }
                        }
                        const visible = correct.filter(
                            (ind) => !responses[ind - 1].stateValues.hidden,
                        );
                        if (
                            visible.length > 1 &&
                            !dependencyValues.allowMultipleMatches
                        ) {
                            if (!warnedMultiple) {
                                diagnostics.push(
                                    codedDiagnostic({
                                        type: "warning",
                                        code: "doenet-w0230",
                                    }),
                                );
                                warnedMultiple = true;
                            }
                            return visible.slice(0, 1);
                        }
                        return visible;
                    },
                );

                return {
                    setValue: { correctMatches },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        // Evaluated as soon as the document loads (it is `forRenderer`), so
        // the warnings raised while working out the correct matches reach the
        // author at once. It carries no answer information to the renderer.
        stateVariableDefinitions.correctMatchesChecked = {
            forRenderer: true,
            returnDependencies: () => ({
                correctMatches: {
                    dependencyType: "stateVariable",
                    variableName: "correctMatches",
                },
            }),
            definition: () => ({
                setValue: { correctMatchesChecked: true },
            }),
        };

        // The display orders. Both shuffles share one desired-variant
        // `indices` list: the premise order followed by the response order.
        stateVariableDefinitions.premiseOrder = {
            description:
                "The indices of the premises, counting from 1, in the order they are displayed for this variant.",
            public: true,
            shadowVariable: true,
            additionalStateVariablesDefined: [
                {
                    variableName: "responseOrder",
                    description:
                        "The indices of the responses, counting from 1, in the order they are displayed for this variant.",
                    public: true,
                    shadowVariable: true,
                    shadowingInstructions: {
                        createComponentOfType: "numberList",
                    },
                },
            ],
            shadowingInstructions: {
                createComponentOfType: "numberList",
            },
            returnDependencies: ({ sharedParameters }) => ({
                numPremises: {
                    dependencyType: "stateVariable",
                    variableName: "numPremises",
                },
                numResponses: {
                    dependencyType: "stateVariable",
                    variableName: "numResponses",
                },
                shuffleOrder: {
                    dependencyType: "stateVariable",
                    variableName: "shuffleOrder",
                },
                variantSeed: {
                    dependencyType: "value",
                    value: sharedParameters.variantSeed,
                },
                rngClass: {
                    dependencyType: "value",
                    value: sharedParameters.rngClass,
                    doNotProxy: true,
                },
                variants: {
                    dependencyType: "variants",
                },
            }),
            definition({ dependencyValues }) {
                const { numPremises, numResponses } = dependencyValues;
                const range = (n) => [...Array(n).keys()].map((x) => x + 1);
                const premiseOrder = range(numPremises);
                const responseOrder = range(numResponses);

                if (!dependencyValues.shuffleOrder) {
                    return { setValue: { premiseOrder, responseOrder } };
                }

                const diagnostics = [];

                const desired =
                    dependencyValues.variants?.desiredVariant?.indices;
                if (desired !== undefined) {
                    const indices = desired.map(Number);
                    const desiredPremises = indices.slice(0, numPremises);
                    const desiredResponses = indices.slice(numPremises);
                    const isPermutation = (list, n) =>
                        list.length === n &&
                        list.every(
                            (x) => Number.isInteger(x) && x >= 1 && x <= n,
                        ) &&
                        new Set(list).size === n;
                    if (
                        indices.length === numPremises + numResponses &&
                        isPermutation(desiredPremises, numPremises) &&
                        isPermutation(desiredResponses, numResponses)
                    ) {
                        return {
                            setValue: {
                                premiseOrder: desiredPremises,
                                responseOrder: desiredResponses,
                            },
                        };
                    }
                    diagnostics.push(
                        codedDiagnostic({
                            type: "info",
                            code: "doenet-i0007",
                            args: { component: "matching" },
                        }),
                    );
                }

                function shuffle(list, rng) {
                    // https://stackoverflow.com/a/12646864
                    for (let i = list.length - 1; i > 0; i--) {
                        const j = Math.floor(rng() * (i + 1));
                        [list[i], list[j]] = [list[j], list[i]];
                    }
                }
                shuffle(
                    premiseOrder,
                    dependencyValues.rngClass(
                        dependencyValues.variantSeed + "po",
                    ),
                );
                shuffle(
                    responseOrder,
                    dependencyValues.rngClass(
                        dependencyValues.variantSeed + "ro",
                    ),
                );

                return {
                    setValue: { premiseOrder, responseOrder },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.generatedVariantInfo = {
            additionalStateVariablesDefined: ["isVariantComponent"],
            returnDependencies: ({
                componentInfoObjects,
                sharedParameters,
            }) => ({
                variantSeed: {
                    dependencyType: "value",
                    value: sharedParameters.variantSeed,
                },
                premiseOrder: {
                    dependencyType: "stateVariable",
                    variableName: "premiseOrder",
                },
                responseOrder: {
                    dependencyType: "stateVariable",
                    variableName: "responseOrder",
                },
                shuffleOrder: {
                    dependencyType: "stateVariable",
                    variableName: "shuffleOrder",
                },
                variantDescendants: {
                    dependencyType: "descendant",
                    componentTypes: Object.keys(
                        componentInfoObjects.componentTypesCreatingVariants,
                    ),
                    variableNames: [
                        "isVariantComponent",
                        "generatedVariantInfo",
                    ],
                    useReplacementsForComposites: true,
                    recurseToMatchedChildren: false,
                    variablesOptional: true,
                    includeNonActiveChildren: true,
                    ignoreReplacementsOfEncounteredComposites: true,
                },
            }),
            definition({ dependencyValues, componentIdx }) {
                const generatedVariantInfo = {
                    seed: dependencyValues.variantSeed,
                    meta: { createdBy: componentIdx },
                };

                if (dependencyValues.shuffleOrder) {
                    generatedVariantInfo.indices = [
                        ...dependencyValues.premiseOrder,
                        ...dependencyValues.responseOrder,
                    ];
                }

                const subvariants = (generatedVariantInfo.subvariants = []);

                for (const descendant of dependencyValues.variantDescendants) {
                    if (descendant.stateValues.isVariantComponent) {
                        subvariants.push(
                            descendant.stateValues.generatedVariantInfo,
                        );
                    } else if (descendant.stateValues.generatedVariantInfo) {
                        subvariants.push(
                            ...descendant.stateValues.generatedVariantInfo
                                .subvariants,
                        );
                    }
                }
                return {
                    setValue: {
                        generatedVariantInfo,
                        isVariantComponent: true,
                    },
                };
            },
        };

        // The reader's matches, as written: for each premise (authored
        // order), the authored indices of the responses it is matched to.
        // Keyed by authored index so a saved state survives the shuffle.
        stateVariableDefinitions.matchState = {
            hasEssential: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    matchState: {
                        get defaultValue() {
                            return [];
                        },
                    },
                },
            }),
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "matchState",
                            value: desiredStateVariableValues.matchState.map(
                                (list) => [...(list ?? [])],
                            ),
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.matchedResponses = {
            description:
                "For each premise, in the order written, the indices of the responses it is currently matched to, counting from 1 in the order written.",
            returnDependencies: () => ({
                matchState: {
                    dependencyType: "stateVariable",
                    variableName: "matchState",
                },
                numPremises: {
                    dependencyType: "stateVariable",
                    variableName: "numPremises",
                },
                activePremiseIndices: {
                    dependencyType: "stateVariable",
                    variableName: "activePremiseIndices",
                },
                activeResponseIndices: {
                    dependencyType: "stateVariable",
                    variableName: "activeResponseIndices",
                },
            }),
            definition({ dependencyValues }) {
                const matchedResponses = [];
                for (let p = 1; p <= dependencyValues.numPremises; p++) {
                    if (!dependencyValues.activePremiseIndices.includes(p)) {
                        matchedResponses.push([]);
                        continue;
                    }
                    const list = dependencyValues.matchState[p - 1] ?? [];
                    matchedResponses.push(
                        list.filter((r) =>
                            dependencyValues.activeResponseIndices.includes(r),
                        ),
                    );
                }
                return { setValue: { matchedResponses } };
            },
        };

        // What the renderer is told about the items is in display slots,
        // never authored indices: premise slot `s` is the premise at
        // position `s` of `premiseOrder`, response slot `s` the response at
        // position `s` of `responseOrder`. Authored order is the key (the
        // items of a `<match>` are written together), and slots are only
        // what the reader already sees. `setMatch` translates them back.
        stateVariableDefinitions.premiseSlotChildIndices = {
            forRenderer: true,
            additionalStateVariablesDefined: [
                { variableName: "responseSlotChildIndices", forRenderer: true },
                { variableName: "activePremiseSlots", forRenderer: true },
                { variableName: "activeResponseSlots", forRenderer: true },
                { variableName: "premiseSlotTexts", forRenderer: true },
                { variableName: "responseSlotTexts", forRenderer: true },
                { variableName: "matchedResponseSlots", forRenderer: true },
            ],
            returnDependencies: () => ({
                premiseOrder: {
                    dependencyType: "stateVariable",
                    variableName: "premiseOrder",
                },
                responseOrder: {
                    dependencyType: "stateVariable",
                    variableName: "responseOrder",
                },
                premiseChildIndices: {
                    dependencyType: "stateVariable",
                    variableName: "premiseChildIndices",
                },
                responseChildIndices: {
                    dependencyType: "stateVariable",
                    variableName: "responseChildIndices",
                },
                activePremiseIndices: {
                    dependencyType: "stateVariable",
                    variableName: "activePremiseIndices",
                },
                activeResponseIndices: {
                    dependencyType: "stateVariable",
                    variableName: "activeResponseIndices",
                },
                premiseTexts: {
                    dependencyType: "stateVariable",
                    variableName: "premiseTexts",
                },
                responseTexts: {
                    dependencyType: "stateVariable",
                    variableName: "responseTexts",
                },
                matchedResponses: {
                    dependencyType: "stateVariable",
                    variableName: "matchedResponses",
                },
            }),
            definition({ dependencyValues }) {
                const { premiseOrder, responseOrder, matchedResponses } =
                    dependencyValues;
                const responseSlotOf = (r) => responseOrder.indexOf(r) + 1;
                const activeSlots = (order, active) =>
                    order.flatMap((ind, i) =>
                        active.includes(ind) ? [i + 1] : [],
                    );
                return {
                    setValue: {
                        premiseSlotChildIndices: premiseOrder.map(
                            (p) => dependencyValues.premiseChildIndices[p - 1],
                        ),
                        responseSlotChildIndices: responseOrder.map(
                            (r) => dependencyValues.responseChildIndices[r - 1],
                        ),
                        activePremiseSlots: activeSlots(
                            premiseOrder,
                            dependencyValues.activePremiseIndices,
                        ),
                        activeResponseSlots: activeSlots(
                            responseOrder,
                            dependencyValues.activeResponseIndices,
                        ),
                        premiseSlotTexts: premiseOrder.map(
                            (p) => dependencyValues.premiseTexts[p - 1],
                        ),
                        responseSlotTexts: responseOrder.map(
                            (r) => dependencyValues.responseTexts[r - 1],
                        ),
                        matchedResponseSlots: premiseOrder.map((p) =>
                            (matchedResponses[p - 1] ?? [])
                                .map(responseSlotOf)
                                .sort((a, b) => a - b),
                        ),
                    },
                };
            },
        };

        stateVariableDefinitions.currentResponses = {
            description:
                "For each premise, in the order written, the text of the responses it is currently matched to, separated by commas.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            isArray: true,
            entryPrefixes: ["currentResponse"],
            returnArraySizeDependencies: () => ({
                numPremises: {
                    dependencyType: "stateVariable",
                    variableName: "numPremises",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numPremises];
            },
            returnArrayDependenciesByKey() {
                return {
                    globalDependencies: {
                        matchedResponses: {
                            dependencyType: "stateVariable",
                            variableName: "matchedResponses",
                        },
                        responseTexts: {
                            dependencyType: "stateVariable",
                            variableName: "responseTexts",
                        },
                    },
                };
            },
            arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
                const currentResponses = {};
                for (const arrayKey of arrayKeys) {
                    const list =
                        globalDependencyValues.matchedResponses[
                            Number(arrayKey)
                        ] ?? [];
                    currentResponses[arrayKey] = list
                        .map(
                            (r) =>
                                globalDependencyValues.responseTexts[r - 1] ??
                                String(r),
                        )
                        .join(", ");
                }
                return { setValue: { currentResponses } };
            },
        };

        stateVariableDefinitions.creditAchievedIfSubmit = {
            returnDependencies: () => ({
                matchedResponses: {
                    dependencyType: "stateVariable",
                    variableName: "matchedResponses",
                },
                correctMatches: {
                    dependencyType: "stateVariable",
                    variableName: "correctMatches",
                },
                activePremiseIndices: {
                    dependencyType: "stateVariable",
                    variableName: "activePremiseIndices",
                },
                matchPartial: {
                    dependencyType: "stateVariable",
                    variableName: "matchPartial",
                },
            }),
            definition({ dependencyValues }) {
                // Hidden premises take no part in grading.
                const active = dependencyValues.activePremiseIndices;
                const creditAchievedIfSubmit = calculateMatchingCredit({
                    matched: active.map(
                        (p) => dependencyValues.matchedResponses[p - 1],
                    ),
                    correct: active.map(
                        (p) => dependencyValues.correctMatches[p - 1],
                    ),
                    matchPartial: dependencyValues.matchPartial,
                });
                return { setValue: { creditAchievedIfSubmit } };
            },
        };

        stateVariableDefinitions.showCheckWork = {
            forRenderer: true,
            returnDependencies: () => ({
                suppressCheckWork: {
                    dependencyType: "stateVariable",
                    variableName: "suppressCheckWork",
                },
                ancestorSuppressingAnswerSubmitButtons: {
                    dependencyType: "ancestor",
                    variableNames: ["suppressAnswerSubmitButtons"],
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        showCheckWork:
                            !dependencyValues.suppressCheckWork &&
                            !dependencyValues
                                .ancestorSuppressingAnswerSubmitButtons
                                ?.stateValues.suppressAnswerSubmitButtons,
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }

    recordVisibilityChange({ isVisible }) {
        this.coreFunctions.requestRecordEvent({
            verb: "visibilityChanged",
            object: {
                componentIdx: this.componentIdx,
                componentType: this.componentType,
            },
            result: { isVisible },
        });
    }

    async _updateMatchState({
        nextMatched,
        result,
        actionId,
        sourceInformation,
        skipRendererUpdate,
    }) {
        await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "matchState",
                    value: nextMatched,
                },
            ],
            actionId,
            sourceInformation,
            skipRendererUpdate: true,
            event: {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: { ...result, response: nextMatched },
            },
        });

        return await this.coreFunctions.triggerChainedActions({
            componentIdx: this.componentIdx,
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    /**
     * Match (`matched: true`) or unmatch premise `premise` to response
     * `response`, both authored 1-based indices. Without
     * `allowMultipleMatches`, matching replaces the premise's previous match.
     * One action serves the select, the checkboxes, the remove buttons and
     * pointer drops. A request that would change nothing is ignored.
     *
     * The renderer names the items by display slot instead, `premiseSlot`
     * and `responseSlot` (see `premiseSlotChildIndices`); given, a slot wins
     * over the authored index.
     */
    async setMatch({
        premise,
        response,
        premiseSlot,
        responseSlot,
        matched = true,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (
            (await this.stateValues.disabled) ||
            (await this.stateValues.fixed)
        ) {
            return;
        }
        if (premiseSlot != null) {
            premise = slotToIndex(
                premiseSlot,
                await this.stateValues.premiseOrder,
            );
        }
        if (responseSlot != null) {
            response = slotToIndex(
                responseSlot,
                await this.stateValues.responseOrder,
            );
        }
        const activePremiseIndices =
            await this.stateValues.activePremiseIndices;
        const activeResponseIndices =
            await this.stateValues.activeResponseIndices;
        if (
            !activePremiseIndices.includes(premise) ||
            !activeResponseIndices.includes(response)
        ) {
            return;
        }

        const matchedResponses = await this.stateValues.matchedResponses;
        const current = matchedResponses[premise - 1] ?? [];
        let next;
        if (matched) {
            if (current.includes(response)) {
                return;
            }
            next = (await this.stateValues.allowMultipleMatches)
                ? [...current, response].sort((a, b) => a - b)
                : [response];
        } else {
            if (!current.includes(response)) {
                return;
            }
            next = current.filter((r) => r !== response);
        }

        const nextMatched = matchedResponses.map((list) => [...list]);
        nextMatched[premise - 1] = next;

        return await this._updateMatchState({
            nextMatched,
            result: { premise, response, matched },
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    /** Remove every match (the Reset button). */
    async clearMatches({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    } = {}) {
        if (
            (await this.stateValues.disabled) ||
            (await this.stateValues.fixed)
        ) {
            return;
        }
        const matchedResponses = await this.stateValues.matchedResponses;
        if (matchedResponses.every((list) => list.length === 0)) {
            return;
        }
        return await this._updateMatchState({
            nextMatched: matchedResponses.map(() => []),
            result: { cleared: true },
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    async submitAnswer({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
        // Set by `submitAllAnswers` when the container submitting this
        // `<matching>` counts the submission against the section-wide attempts.
        usesContainerAttempt = false,
    }) {
        return await submitScoredComponentResponses({
            component: this,
            responseComponentType: "text",
            describeResponse: (text) => text,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            usesContainerAttempt,
        });
    }

    static setUpVariant({
        serializedComponent,
        sharedParameters,
        descendantVariantComponents,
    }) {
        setUpVariantSeedAndRng({
            serializedComponent,
            sharedParameters,
            descendantVariantComponents,
        });
    }

    /**
     * Count the premises and responses a serialized `<matching>` will have,
     * looking inside `<match>` wrappers. Returns null when a composite child
     * could produce items, since then the count is not known in advance.
     */
    static _countItems(serializedComponent, componentInfoObjects) {
        let numPremises = 0;
        let numResponses = 0;

        function visit(children, insideMatch) {
            for (const child of children ?? []) {
                if (typeof child === "string") {
                    continue;
                }
                if (child.componentType === "premise") {
                    numPremises++;
                } else if (child.componentType === "response") {
                    numResponses++;
                } else if (child.componentType === "match" && !insideMatch) {
                    if (!visit(child.children, true)) {
                        return false;
                    }
                } else if (
                    child.componentType !== "setup" &&
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: child.componentType,
                        baseComponentType: "_composite",
                    })
                ) {
                    return false;
                }
            }
            return true;
        }

        if (!visit(serializedComponent.children, false)) {
            return null;
        }
        return { numPremises, numResponses };
    }

    static determineNumberOfUniqueVariants({
        serializedComponent,
        componentInfoObjects,
        infoDiagnostics,
    }) {
        const cachedNumVariants = serializedComponent.variants?.numVariants;
        if (cachedNumVariants !== undefined) {
            return { success: true, numVariants: cachedNumVariants };
        }

        if (!shufflesOrder(serializedComponent)) {
            return super.determineNumberOfUniqueVariants({
                serializedComponent,
                componentInfoObjects,
                infoDiagnostics,
            });
        }

        const counts = Matching._countItems(
            serializedComponent,
            componentInfoObjects,
        );
        if (counts === null) {
            return { success: false };
        }
        const { numPremises, numResponses } = counts;
        const numberOfPermutations =
            factorial(numPremises) * factorial(numResponses);

        const result = super.determineNumberOfUniqueVariants({
            serializedComponent,
            componentInfoObjects,
            infoDiagnostics,
        });
        if (!result.success) {
            return { success: false };
        }

        const numVariants = result.numVariants * numberOfPermutations;

        serializedComponent.variants.numVariants = numVariants;
        serializedComponent.variants.uniqueVariantData = {
            numVariantsByDescendant:
                serializedComponent.variants.uniqueVariantData
                    .numVariantsByDescendant,
            numberOfPermutations,
            numPremises,
            numResponses,
        };

        return { success: true, numVariants };
    }

    static getUniqueVariant({
        serializedComponent,
        variantIndex,
        componentInfoObjects,
    }) {
        const numVariants = serializedComponent.variants?.numVariants;
        if (numVariants === undefined) {
            return { success: false };
        }
        if (
            !Number.isInteger(variantIndex) ||
            variantIndex < 1 ||
            variantIndex > numVariants
        ) {
            return { success: false };
        }

        if (!shufflesOrder(serializedComponent)) {
            return super.getUniqueVariant({
                serializedComponent,
                variantIndex,
                componentInfoObjects,
            });
        }

        const {
            numVariantsByDescendant,
            numberOfPermutations,
            numPremises,
            numResponses,
        } = serializedComponent.variants.uniqueVariantData;
        const descendantVariantComponents =
            serializedComponent.variants.descendantVariantComponents;

        const numbersOfOptions = [...numVariantsByDescendant];
        numbersOfOptions.push(numberOfPermutations);

        const indicesForEachOption = enumerateCombinations({
            numberOfOptionsByIndex: numbersOfOptions,
            maxNumber: variantIndex,
        })[variantIndex - 1].map((x) => x + 1);

        // Split the combined permutation index into one for the premises
        // and one for the responses.
        const permutationsIndex = indicesForEachOption.pop() - 1;
        const numResponsePermutations = factorial(numResponses);
        const premisePermutationIndex =
            Math.floor(permutationsIndex / numResponsePermutations) + 1;
        const responsePermutationIndex =
            (permutationsIndex % numResponsePermutations) + 1;

        const range = (n) => [...Array(n).keys()].map((x) => x + 1);
        const indices = [
            ...permutationAtIndex(range(numPremises), premisePermutationIndex),
            ...permutationAtIndex(
                range(numResponses),
                responsePermutationIndex,
            ),
        ];

        let haveNontrivialSubvariants = false;
        const subvariants = [];
        for (
            let descendantNum = 0;
            descendantNum < numVariantsByDescendant.length;
            descendantNum++
        ) {
            if (numVariantsByDescendant[descendantNum] > 1) {
                const descendant = descendantVariantComponents[descendantNum];
                const compClass =
                    componentInfoObjects.allComponentClasses[
                        descendant.componentType
                    ];
                const result = compClass.getUniqueVariant({
                    serializedComponent: descendant,
                    variantIndex: indicesForEachOption[descendantNum],
                    componentInfoObjects,
                });
                if (!result.success) {
                    return { success: false };
                }
                subvariants.push(result.desiredVariant);
                haveNontrivialSubvariants = true;
            } else {
                subvariants.push({});
            }
        }

        const desiredVariant = { indices };
        if (haveNontrivialSubvariants) {
            desiredVariant.subvariants = subvariants;
        }

        return { success: true, desiredVariant };
    }
}
