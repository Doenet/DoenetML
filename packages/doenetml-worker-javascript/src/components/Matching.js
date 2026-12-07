import BlockScoredComponent from "./abstract/BlockScoredComponent";
import { combinationAtIndex, permutationAtIndex } from "@doenet/utils";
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
import { shufflesOrder } from "../utils/permutations";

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

/**
 * A, B, …, Z, AA, AB, … for display position `n` (from 1), as the renderer
 * letters the responses.
 */
function letterFor(n) {
    let s = "";
    let k = n;
    while (k > 0) {
        const r = (k - 1) % 26;
        s = String.fromCharCode(65 + r) + s;
        k = Math.floor((k - 1) / 26);
    }
    return s;
}

function factorial(n) {
    let result = 1;
    for (let i = 2; i <= n; i++) {
        result *= i;
    }
    return result;
}

/**
 * The composite index of the innermost range in `ranges` (replacement ranges
 * of a child dependency, `compositeReplacementRange`) that contains child
 * `ind` and whose composite is in `wanted`, or undefined.
 */
export function innermostRange(ranges, ind, wanted) {
    let best = null;
    for (const range of ranges ?? []) {
        if (
            wanted.has(range.compositeIdx) &&
            range.firstInd <= ind &&
            ind <= range.lastInd &&
            (best === null ||
                range.lastInd - range.firstInd < best.lastInd - best.firstInd)
        ) {
            best = range;
        }
    }
    return best?.compositeIdx;
}

/**
 * The authored index of the item at display slot `slot` of `order`, or
 * `undefined` for a slot that is not a whole number in range.
 */
export function slotToIndex(slot, order) {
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

        attributes.showItemFeedback = {
            createPrimitiveOfType: "boolean",
            createStateVariable: "showItemFeedback",
            defaultValue: false,
            public: true,
            highlighted: true,
            description:
                "Whether, after Check Work, to mark each item that needs another look (without saying where it goes). Marks clear as soon as anything is moved.",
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

        // The tag the diagnostics name: `matching`, or a subclass's.
        const componentType = this.componentType;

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
                responseComponentType: "numberList",
                missingValue: [],
                descriptions: {
                    numSubmittedResponses:
                        "The number of premises in the most recent submission.",
                    submittedResponses:
                        "For each premise, in the order written, the indices of the responses it was matched to in the most recent submission, counting from 1 in the order written.",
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
                            args: { component: componentType },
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
            definition({ dependencyValues, componentInfoObjects }) {
                // Every child is sent to the renderer, which places only the
                // premises and responses (by their slot child indices) and
                // the description. The positions found here are positions in
                // the child dependency, where a list child counts as its
                // entries; the renderer gets a list as its entries too, but
                // only if the list is among the children to render. Sending
                // only the items and the description would send a stray list
                // child (a `<numberList>`, a list reference) as one place,
                // and every item after it would be drawn in the wrong slot.
                const types = dependencyValues.allChildren.map((child) =>
                    typeof child === "object" && child !== null
                        ? child.componentType
                        : undefined,
                );
                // By inheritance, so a `<card>` counts as a premise.
                const isType = (type, baseComponentType) =>
                    typeof type === "string" &&
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: type,
                        baseComponentType,
                    });
                const descriptionChildInd = types.lastIndexOf("description");
                const premiseChildIndices = types.flatMap((type, ind) =>
                    isType(type, "premise") ? [ind] : [],
                );
                const responseChildIndices = types.flatMap((type, ind) =>
                    isType(type, "response") ? [ind] : [],
                );

                return {
                    setValue: {
                        childIndicesToRender: types.map((_, ind) => ind),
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
                            code: "doenet-w0242",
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
                // Item text goes into option labels, announcements and the
                // submission record, so surrounding and repeated white space
                // (from markup written across lines) is dropped.
                const clean = (text) =>
                    typeof text === "string"
                        ? text.replace(/\s+/g, " ").trim()
                        : "";
                const activePremiseIndices = active(
                    dependencyValues.premiseChildren,
                );
                const diagnostics = [];
                if (
                    dependencyValues.premiseChildren.length > 0 &&
                    activePremiseIndices.length === 0
                ) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0241",
                            args: { component: componentType },
                        }),
                    );
                }
                return {
                    sendDiagnostics: diagnostics,
                    setValue: {
                        itemInfo: null,
                        activePremiseIndices,
                        activeResponseIndices: active(
                            dependencyValues.responseChildren,
                        ),
                        premiseTexts: dependencyValues.premiseChildren.map(
                            (item) => clean(item.stateValues.text),
                        ),
                        responseTexts: dependencyValues.responseChildren.map(
                            (item) => clean(item.stateValues.text),
                        ),
                    },
                };
            },
        };

        // The composites that made premises or responses: their component
        // indices, so `correctMatches` can learn which are `<match>`es.
        stateVariableDefinitions.itemCompositeIndices = {
            returnDependencies: () => ({
                premiseChildren: {
                    dependencyType: "child",
                    childGroups: ["premises"],
                },
                responseChildren: {
                    dependencyType: "child",
                    childGroups: ["responses"],
                },
            }),
            definition({ dependencyValues }) {
                const indices = new Set();
                for (const children of [
                    dependencyValues.premiseChildren,
                    dependencyValues.responseChildren,
                ]) {
                    for (const range of children.compositeReplacementRange ??
                        []) {
                        indices.add(range.compositeIdx);
                    }
                }
                return {
                    setValue: {
                        itemCompositeIndices: [...indices].sort(
                            (a, b) => a - b,
                        ),
                    },
                };
            },
        };

        // An item belongs to the innermost `<match>` whose replacement range
        // contains it, also when it reached the match through another
        // composite (a `<repeat>`, `<group>`, `<conditionalContent>` or a
        // reference); of the responses in a match, the first is its
        // response and any others are distractors. An item with no such
        // range falls back to the `matchGroup` its `<match>` gave it, unless
        // that `<match>` is one of this matching's own (see `fallbackGroup`).
        stateVariableDefinitions.correctMatches = {
            description:
                "For each premise, in the order written, the indices (counting from 1, in the order written) of the responses that are its correct matches.",
            stateVariablesDeterminingDependencies: ["itemCompositeIndices"],
            returnDependencies: ({ stateValues }) => ({
                ...Object.fromEntries(
                    stateValues.itemCompositeIndices.map(
                        (componentIdx, ind) => [
                            `composite${ind}`,
                            {
                                dependencyType: "componentIdentity",
                                componentIdx,
                            },
                        ],
                    ),
                ),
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
                    variableNames: [
                        "matchGroup",
                        "hidden",
                        "shadowSourceIndices",
                    ],
                },
                allowMultipleMatches: {
                    dependencyType: "stateVariable",
                    variableName: "allowMultipleMatches",
                },
            }),
            definition({ dependencyValues, componentInfoObjects }) {
                const diagnostics = [];
                const responses = dependencyValues.responseChildren;

                const matchIndices = new Set();
                for (const [name, value] of Object.entries(dependencyValues)) {
                    if (
                        name.startsWith("composite") &&
                        value &&
                        componentInfoObjects.isInheritedComponentType({
                            inheritedComponentType: value.componentType,
                            baseComponentType: "match",
                        })
                    ) {
                        matchIndices.add(value.componentIdx);
                    }
                }

                // A `<match>` inside another `<match>`: its items belong to
                // the inner one, which the author may not expect. Ranges
                // count positions in their own list (premises or responses).
                const nestedMatches = new Set();
                for (const children of [
                    dependencyValues.premiseChildren,
                    responses,
                ]) {
                    const matchRanges = (
                        children.compositeReplacementRange ?? []
                    ).filter((range) => matchIndices.has(range.compositeIdx));
                    for (const inner of matchRanges) {
                        for (const outer of matchRanges) {
                            if (
                                inner.compositeIdx !== outer.compositeIdx &&
                                outer.firstInd <= inner.firstInd &&
                                inner.lastInd <= outer.lastInd &&
                                (inner.lastInd - inner.firstInd <
                                    outer.lastInd - outer.firstInd ||
                                    // the same items: the later-made one
                                    // is inside
                                    (inner.firstInd === outer.firstInd &&
                                        inner.compositeIdx >
                                            outer.compositeIdx))
                            ) {
                                nestedMatches.add(inner.compositeIdx);
                            }
                        }
                    }
                }
                for (const [name, value] of Object.entries(dependencyValues)) {
                    if (
                        name.startsWith("composite") &&
                        value &&
                        nestedMatches.has(value.componentIdx)
                    ) {
                        diagnostics.push(
                            codedDiagnostic({
                                type: "warning",
                                code: "doenet-w0240",
                                position: value.position,
                                sourceDoc: value.sourceDoc,
                            }),
                        );
                    }
                }
                // The `matchGroup` an item was given is used only when the
                // item is in none of this matching's `<match>`es and that
                // group is not one of them either (a copy of the matching).
                // An item copied out of one of this matching's `<match>`es
                // (`<premise extend="$p" />` written outside it) is in no
                // match, as where it is written says.
                const fallbackGroup = (item) => {
                    const group = item.stateValues.matchGroup;
                    return matchIndices.has(group) ? null : group;
                };
                const premiseGroups = dependencyValues.premiseChildren.map(
                    (premise, ind) =>
                        innermostRange(
                            dependencyValues.premiseChildren
                                .compositeReplacementRange,
                            ind,
                            matchIndices,
                        ) ?? fallbackGroup(premise),
                );
                const groupsWithResponse = new Set();
                // `<match>`es with more than one response, also when the
                // others were made by a composite inside the match
                const matchesWithExtraResponses = new Set();
                const responseGroups = responses.map((response, ind) => {
                    const group = innermostRange(
                        responses.compositeReplacementRange,
                        ind,
                        matchIndices,
                    );
                    if (group === undefined) {
                        return fallbackGroup(response);
                    }
                    if (groupsWithResponse.has(group)) {
                        matchesWithExtraResponses.add(group);
                        return null;
                    }
                    groupsWithResponse.add(group);
                    return group;
                });
                for (const [name, value] of Object.entries(dependencyValues)) {
                    if (
                        name.startsWith("composite") &&
                        value &&
                        matchesWithExtraResponses.has(value.componentIdx)
                    ) {
                        diagnostics.push(
                            codedDiagnostic({
                                type: "warning",
                                code: "doenet-w0231",
                                position: value.position,
                                sourceDoc: value.sourceDoc,
                            }),
                        );
                    }
                }
                // A response is found by its own index or, in a copy of the
                // `<matching>` (`extend`), whose `matches` references still
                // name the original's responses, by the components it copies.
                const responseIndexByComponentIdx = new Map(
                    responses.map((r, ind) => [r.componentIdx, ind + 1]),
                );
                responses.forEach((r, ind) => {
                    for (const sourceIdx of r.stateValues.shadowSourceIndices ??
                        []) {
                        if (!responseIndexByComponentIdx.has(sourceIdx)) {
                            responseIndexByComponentIdx.set(sourceIdx, ind + 1);
                        }
                    }
                });

                const correctMatches = dependencyValues.premiseChildren.map(
                    (premise, premiseInd) => {
                        if (premise.stateValues.hidden) {
                            return [];
                        }
                        const correct = [];
                        // one warning of each kind per premise, at it
                        let warnedReference = false;
                        const group = premiseGroups[premiseInd];
                        if (group !== null && group !== undefined) {
                            responses.forEach((r, ind) => {
                                if (responseGroups[ind] === group) {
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
                                            position: premise.position,
                                            sourceDoc: premise.sourceDoc,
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
                            diagnostics.push(
                                codedDiagnostic({
                                    type: "warning",
                                    code: "doenet-w0230",
                                    position: premise.position,
                                    sourceDoc: premise.sourceDoc,
                                }),
                            );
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
                            args: { component: componentType },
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
                allowMultipleMatches: {
                    dependencyType: "stateVariable",
                    variableName: "allowMultipleMatches",
                },
            }),
            definition({ dependencyValues }) {
                // The saved state may be old or tampered with: keep only
                // active responses, each once, sorted, and at most one per
                // premise without `allowMultipleMatches`.
                const matchState = Array.isArray(dependencyValues.matchState)
                    ? dependencyValues.matchState
                    : [];
                const matchedResponses = [];
                for (let p = 1; p <= dependencyValues.numPremises; p++) {
                    const list = matchState[p - 1];
                    if (
                        !dependencyValues.activePremiseIndices.includes(p) ||
                        !Array.isArray(list)
                    ) {
                        matchedResponses.push([]);
                        continue;
                    }
                    let kept = [
                        ...new Set(
                            list.filter((r) =>
                                dependencyValues.activeResponseIndices.includes(
                                    r,
                                ),
                            ),
                        ),
                    ];
                    if (!dependencyValues.allowMultipleMatches) {
                        kept = kept.slice(0, 1);
                    }
                    matchedResponses.push(kept.sort((a, b) => a - b));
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

        // What a submission records: for each premise, the authored indices
        // of its responses (the indices `matchState` uses), so a record can
        // be graded again and two responses with the same text, or with no
        // text, are told apart. The readable text goes only into the
        // record's `responseText` (`submitAnswer`).
        stateVariableDefinitions.currentResponses = {
            description:
                "For each premise, in the order written, the indices of the responses it is currently matched to, counting from 1 in the order written.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "numberList",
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
                    },
                };
            },
            arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
                const currentResponses = {};
                for (const arrayKey of arrayKeys) {
                    currentResponses[arrayKey] = [
                        ...(globalDependencyValues.matchedResponses[
                            Number(arrayKey)
                        ] ?? []),
                    ];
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
                // Nothing matched earns nothing, even where distractor
                // premises would be right left unmatched (Anurag's decision,
                // 5 Dec 2026). Once anything is matched, they count.
                if (
                    active.every(
                        (p) =>
                            (dependencyValues.matchedResponses[p - 1] ?? [])
                                .length === 0,
                    )
                ) {
                    return { setValue: { creditAchievedIfSubmit: 0 } };
                }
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

        // The premises to mark "Check this item" after Check Work, by
        // authored index, from the submitted responses only: each matched
        // premise whose score is below 1, i.e. whose submitted response
        // indices are not exactly its correct ones. Indices, not texts, so
        // two responses with the same text, or with no text, are told
        // apart. An unmatched premise is never marked: that would tell
        // which premises are distractors. `<cardSort>` overrides this.
        stateVariableDefinitions.submittedItemsToCheck = {
            returnDependencies: () => ({
                submittedResponses: {
                    dependencyType: "stateVariable",
                    variableName: "submittedResponses",
                },
                correctMatches: {
                    dependencyType: "stateVariable",
                    variableName: "correctMatches",
                },
                activePremiseIndices: {
                    dependencyType: "stateVariable",
                    variableName: "activePremiseIndices",
                },
            }),
            definition({ dependencyValues }) {
                const { submittedResponses, correctMatches } = dependencyValues;
                const sorted = (list) => [...list].sort((a, b) => a - b);
                const submittedItemsToCheck = [];
                if (submittedResponses.length === correctMatches.length) {
                    for (const p of dependencyValues.activePremiseIndices) {
                        const submitted = submittedResponses[p - 1];
                        if (
                            !Array.isArray(submitted) ||
                            submitted.length === 0
                        ) {
                            continue;
                        }
                        const given = sorted(submitted);
                        const correct = sorted(correctMatches[p - 1] ?? []);
                        if (
                            given.length !== correct.length ||
                            given.some((r, ind) => r !== correct[ind])
                        ) {
                            submittedItemsToCheck.push(p);
                        }
                    }
                }
                return { setValue: { submittedItemsToCheck } };
            },
        };

        // The renderer's item feedback: the display slots of the premises
        // to mark, and how many. Empty unless `showItemFeedback`,
        // `showCorrectness`, not `handGraded`, a submission exists and
        // nothing has changed since (`justSubmitted`), so any move clears
        // every mark.
        stateVariableDefinitions.itemFeedback = {
            forRenderer: true,
            additionalStateVariablesDefined: [
                { variableName: "numItemFeedback", forRenderer: true },
            ],
            returnDependencies: () => ({
                showItemFeedback: {
                    dependencyType: "stateVariable",
                    variableName: "showItemFeedback",
                },
                showCorrectness: {
                    dependencyType: "stateVariable",
                    variableName: "showCorrectness",
                },
                handGraded: {
                    dependencyType: "stateVariable",
                    variableName: "handGraded",
                },
                numSubmissions: {
                    dependencyType: "stateVariable",
                    variableName: "numSubmissions",
                },
                justSubmitted: {
                    dependencyType: "stateVariable",
                    variableName: "justSubmitted",
                },
                premiseOrder: {
                    dependencyType: "stateVariable",
                    variableName: "premiseOrder",
                },
                submittedItemsToCheck: {
                    dependencyType: "stateVariable",
                    variableName: "submittedItemsToCheck",
                },
            }),
            definition({ dependencyValues }) {
                let itemFeedback = [];
                if (
                    dependencyValues.showItemFeedback &&
                    dependencyValues.showCorrectness &&
                    !dependencyValues.handGraded &&
                    dependencyValues.numSubmissions > 0 &&
                    dependencyValues.justSubmitted
                ) {
                    const { premiseOrder } = dependencyValues;
                    itemFeedback = dependencyValues.submittedItemsToCheck
                        .map((p) => premiseOrder.indexOf(p) + 1)
                        .filter((slot) => slot > 0)
                        .sort((a, b) => a - b);
                }
                return {
                    setValue: {
                        itemFeedback,
                        numItemFeedback: itemFeedback.length,
                    },
                };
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
                // `response` (if any) is the response just matched or
                // unmatched; `matches` is every premise's matches after it.
                result: { ...result, matches: nextMatched },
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
     * Match (`matched: true`) or unmatch the premise shown in slot
     * `premiseSlot` to the response shown in slot `responseSlot`, slots being
     * display positions (see `premiseSlotChildIndices`). Without
     * `allowMultipleMatches`, matching replaces the premise's previous match.
     * One action serves the select, the checkboxes, the remove buttons and
     * pointer drops. A request that would change nothing is ignored.
     *
     * There is deliberately no way to name items by authored index: matching
     * premise k to response k for every k would answer a problem written
     * with `<match>` without looking at anything.
     */
    async setMatch({
        premiseSlot,
        responseSlot,
        matched = true,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (
            typeof matched !== "boolean" ||
            (await this.stateValues.disabled) ||
            (await this.stateValues.fixed)
        ) {
            return;
        }
        const premise = slotToIndex(
            premiseSlot,
            await this.stateValues.premiseOrder,
        );
        const response = slotToIndex(
            responseSlot,
            await this.stateValues.responseOrder,
        );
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
        // A fixed matching cannot change, and `creditAchieved` is not
        // updated for it, so it records no submission either.
        if (await this.stateValues.fixed) {
            return;
        }
        // A grader reading the record sees each premise's responses as
        // text; an item with no text is named by the letter it is shown
        // with.
        const responseTexts = await this.stateValues.responseTexts;
        const activeResponseIndices =
            await this.stateValues.activeResponseIndices;
        // the responses shown, in display order, as the renderer letters them
        const shownResponses = (await this.stateValues.responseOrder).filter(
            (r) => activeResponseIndices.includes(r),
        );
        return await submitScoredComponentResponses({
            component: this,
            responseComponentType: "numberList",
            describeResponse: (indices) =>
                indices
                    .map(
                        (r) =>
                            responseTexts[r - 1] ||
                            letterFor(shownResponses.indexOf(r) + 1),
                    )
                    .join(", "),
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

        // By inheritance, so a `<card>` counts as a premise and a `<pile>`
        // as a `<match>`.
        const isType = (child, baseComponentType) =>
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: child.componentType,
                baseComponentType,
            });

        function visit(children, insideMatch) {
            for (const child of children ?? []) {
                if (typeof child === "string") {
                    continue;
                }
                if (isType(child, "premise")) {
                    numPremises++;
                } else if (isType(child, "response")) {
                    numResponses++;
                } else if (isType(child, "match") && !insideMatch) {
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

        // Worked out directly from the index, as `<choiceInput>` and
        // `<parsons>` do: a document can have millions of unique variants,
        // and enumerating every combination up to this one allocates for
        // each of them.
        const combination = combinationAtIndex({
            numberOfOptionsByIndex: numbersOfOptions,
            index: variantIndex - 1,
        });
        if (combination === undefined) {
            return { success: false };
        }
        const indicesForEachOption = combination.map((x) => x + 1);

        // Split the combined permutation index into one for the premises
        // and one for the responses.
        const permutationsIndex = indicesForEachOption.pop() - 1;
        const numResponsePermutations = factorial(numResponses);
        const range = (n) => [...Array(n).keys()].map((x) => x + 1);
        const premiseOrder = permutationAtIndex({
            values: range(numPremises),
            index: Math.floor(permutationsIndex / numResponsePermutations),
        });
        const responseOrder = permutationAtIndex({
            values: range(numResponses),
            index: permutationsIndex % numResponsePermutations,
        });
        if (premiseOrder === undefined || responseOrder === undefined) {
            return { success: false };
        }
        const indices = [...premiseOrder, ...responseOrder];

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
