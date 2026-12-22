import Matching, { innermostRange, slotToIndex } from "./Matching";
import { codedDiagnostic } from "../utils/diagnostics";
import { returnLocalizedDefaultStateVariableDefinition } from "../utils/contentLocale";
import {
    returnSubmittedResponsesStateVariableDefinitions,
    submitScoredComponentResponses,
} from "../utils/answer";
import { calculateCardSortCredit } from "../utils/cardSort";

/**
 * The pile of each card, in the order written, from the saved `matchState`
 * (one entry per card, holding at most one pile number): a pile number, or
 * 0 for a card in the pool. Hidden cards keep their pile.
 *
 * What does not fit is let go rather than guessed at: an entry with more
 * than one value, or a value that is not a whole number from 1 to the
 * number of cards (a new pile takes the smallest free number, so no valid
 * state holds a larger one), puts that card in the pool; and a saved state
 * with a different number of entries than there are cards puts every card
 * in the pool, since a card added or removed in the middle of the source
 * shifts the cards after it.
 */
export function restorePileOfCard(matchState, numCards) {
    if (!Array.isArray(matchState) || matchState.length !== numCards) {
        return Array(numCards).fill(0);
    }
    return matchState.map((entry) =>
        Array.isArray(entry) &&
        entry.length === 1 &&
        Number.isInteger(entry[0]) &&
        entry[0] >= 1 &&
        entry[0] <= numCards
            ? entry[0]
            : 0,
    );
}

/**
 * The smallest pile number that no card uses, leaving out the cards at the
 * (0-based) positions in `ignore`. Pile numbers are never reused while a
 * pile has a card, hidden or not, and never renumbered.
 */
function smallestFreePile(pileOfCard, ignore = []) {
    const used = new Set(
        pileOfCard.filter((pile, ind) => pile > 0 && !ignore.includes(ind)),
    );
    let pile = 1;
    while (used.has(pile)) {
        pile++;
    }
    return pile;
}

/**
 * Piles as lists of positions (counting from 0) among the active cards, in
 * the order written, from each active card's pile (`undefined` for none):
 * the piles in ascending pile number.
 */
function groupIntoPiles(pileOfActiveCard) {
    const byPile = new Map();
    pileOfActiveCard.forEach((pile, ind) => {
        if (pile === undefined) {
            return;
        }
        if (!byPile.has(pile)) {
            byPile.set(pile, []);
        }
        byPile.get(pile).push(ind);
    });
    return [...byPile.keys()]
        .sort((a, b) => a - b)
        .map((pile) => byPile.get(pile));
}

/**
 * An open card sort: the reader sorts a shuffled pool of `<card>`s into
 * unlabeled piles of their own making, so that the cards in each pile belong
 * together. The author writes the correct sorting with `<pile>`s; a card
 * outside any pile belongs alone. Grading pairs the reader's piles with the
 * key's, whatever their numbers, and counts the cards that would not have to
 * move (`calculateCardSortCredit`).
 *
 * It is `<matching>`'s engine in open mode (`openSort`): cards are premises,
 * the saved state is the same `matchState` (each card's entry holds its pile
 * number), and the renderer is the same. What differs is the key (built from
 * piles), the credit, the recorded response (each card's pile number) and
 * the actions, which make and remove piles.
 *
 * Pile numbers are stable: a new pile takes the smallest number no card
 * uses, a pile keeps its number while it has a card, and nothing is
 * renumbered.
 */
export default class CardSort extends Matching {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            setMatchWith: this.setMatchWith.bind(this),
        });
    }

    static componentType = "cardSort";

    // Drawn by `<matching>`'s renderer, in its open mode. Without this the
    // renderer type would be the component type, which has no renderer.
    static rendererType = "matching";

    static openSort = true;

    static componentDocs = {
        summary:
            "An open card sort: the reader sorts `<card>`s into piles of their own making, and is graded against the author's `<pile>`s",
    };

    // A `<pile>` is a composite, expanded into its cards, so it has no
    // child group; tell the schema it is allowed here.
    static additionalSchemaChildren = ["pile"];

    static createAttributesObject() {
        const attributes = super.createAttributesObject();

        delete attributes.allowMultipleMatches;
        delete attributes.premisesLabel;
        delete attributes.responsesLabel;

        // Random piles of the right sizes would earn half credit or more on
        // average, so a card sort is all-or-nothing unless told otherwise.
        attributes.matchPartial = {
            ...attributes.matchPartial,
            defaultValue: false,
            description:
                "Whether to give partial credit: the share of cards that would not have to move to make the sorting correct. When false (the default), credit is given only when the piles are exactly the correct ones.",
        };

        attributes.shuffleOrder = {
            ...attributes.shuffleOrder,
            description:
                "Whether the cards are displayed in an order randomized per variant. When false they appear in the order written, which shows which cards belong together.",
        };

        attributes.showNumPiles = {
            createPrimitiveOfType: "boolean",
            createStateVariable: "showNumPiles",
            defaultValue: false,
            public: true,
            highlighted: true,
            description:
                "Whether to tell the reader how many piles the correct sorting has.",
        };

        attributes.poolLabel = {
            createComponentOfType: "text",
            createStateVariable: "poolLabelPreLocalize",
            defaultValue: "Cards",
            highlighted: true,
            description: "Heading of the cards not yet in a pile.",
        };
        attributes.pilesLabel = {
            createComponentOfType: "text",
            createStateVariable: "pilesLabelPreLocalize",
            defaultValue: "Piles",
            highlighted: true,
            description: "Heading of the reader's piles.",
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
                componentTypes: ["card"],
            },
            // No responses, but `<matching>`'s state variables read the group.
            {
                group: "responses",
                componentTypes: [],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        stateVariableDefinitions.openSort = {
            forRenderer: true,
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { openSort: true } }),
        };

        // A card is in one pile at a time.
        stateVariableDefinitions.allowMultipleMatches = {
            forRenderer: true,
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { allowMultipleMatches: false } }),
        };

        Object.assign(stateVariableDefinitions, {
            poolLabel: returnLocalizedDefaultStateVariableDefinition({
                name: "poolLabel",
                translatedDefault: (t) => t("cardsort-pool-label"),
                description: "Heading of the cards not yet in a pile.",
            }),
            pilesLabel: returnLocalizedDefaultStateVariableDefinition({
                name: "pilesLabel",
                translatedDefault: (t) => t("cardsort-piles-label"),
                description: "Heading of the reader's piles.",
            }),
        });

        // The renderer's two column headings.
        for (const [name, source] of [
            ["premisesLabel", "poolLabel"],
            ["responsesLabel", "pilesLabel"],
        ]) {
            stateVariableDefinitions[name] = {
                forRenderer: true,
                returnDependencies: () => ({
                    source: {
                        dependencyType: "stateVariable",
                        variableName: source,
                    },
                }),
                definition: ({ dependencyValues }) => ({
                    setValue: { [name]: dependencyValues.source },
                }),
            };
        }

        Object.assign(
            stateVariableDefinitions,
            returnSubmittedResponsesStateVariableDefinitions({
                responseComponentType: "integer",
                missingValue: 0,
                descriptions: {
                    numSubmittedResponses:
                        "The number of cards in the most recent submission.",
                    submittedResponses:
                        "For each card, in the order written, the number of the pile it was in at the most recent submission, or 0 if it was in no pile.",
                },
            }),
        );

        // Every child is sent to the renderer, which places only the cards
        // (by `premiseSlotChildIndices`) and the description. The positions
        // these variables give are positions in the child dependency, where
        // a list child counts as its entries; the renderer gets a list as
        // its entries too, but only if the list is among the children to
        // render. With `<matching>`'s choice (premises, responses and the
        // description only), a stray list child, such as `<numberList>`,
        // would be sent as one empty place and every card after it would be
        // drawn in the wrong slot. Sending all children keeps the two
        // counts the same, whatever stray children there are.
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
                const types = dependencyValues.allChildren.map((child) =>
                    typeof child === "object" && child !== null
                        ? child.componentType
                        : undefined,
                );
                const premiseChildIndices = types.flatMap((type, ind) =>
                    typeof type === "string" &&
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: type,
                        baseComponentType: "card",
                    })
                        ? [ind]
                        : [],
                );
                return {
                    setValue: {
                        childIndicesToRender: types.map((_, ind) => ind),
                        premiseChildIndices,
                        responseChildIndices: [],
                        descriptionChildInd: types.lastIndexOf("description"),
                    },
                };
            },
            markStale: () => ({ updateRenderedChildren: true }),
        };

        stateVariableDefinitions.numPremises = {
            description: "The number of `<card>`s.",
            public: true,
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({
                cardChildren: {
                    dependencyType: "child",
                    childGroups: ["premises"],
                },
            }),
            definition({ dependencyValues }) {
                const numPremises = dependencyValues.cardChildren.length;
                const diagnostics = [];
                if (numPremises === 0) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0243",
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
            forRenderer: true,
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { numResponses: 0 } }),
        };

        // The composites that made cards of the card sort: for each, the
        // range of cards (positions among the cards, in the order written)
        // it made. Read by `correctMatches` to find each card's `<pile>`.
        stateVariableDefinitions.cardCompositeRanges = {
            returnDependencies: () => ({
                cardChildren: {
                    dependencyType: "child",
                    childGroups: ["premises"],
                },
            }),
            definition({ dependencyValues }) {
                const ranges =
                    dependencyValues.cardChildren.compositeReplacementRange ??
                    [];
                return {
                    setValue: {
                        cardCompositeRanges: ranges
                            .filter((range) => range.lastInd >= range.firstInd)
                            .map((range) => ({
                                compositeIdx: range.compositeIdx,
                                firstInd: range.firstInd,
                                lastInd: range.lastInd,
                            })),
                    },
                };
            },
        };

        // The key. For each card in the order written, `[k]`, where `k` is
        // the number of its pile in the correct sorting (counting from 1, the
        // piles in the order of their first card), or `[]` for a hidden
        // card. A card belongs to the innermost `<pile>` that made it, also
        // when it reached the pile through another composite (a `<repeat>`,
        // `<group>`, `<conditionalContent>` or a reference): the pile's
        // replacement range contains it. A card with no such range falls
        // back to the `matchGroup` its `<pile>` gave it, unless that `<pile>`
        // is one of this card sort's own (see `fallbackGroup`). A card
        // outside any pile is a pile of its own. Never sent to the
        // renderer.
        stateVariableDefinitions.correctMatches = {
            description:
                "For each card, in the order written, the number of its pile in the correct sorting.",
            additionalStateVariablesDefined: ["numKeyPiles"],
            stateVariablesDeterminingDependencies: ["cardCompositeRanges"],
            returnDependencies({ stateValues }) {
                const dependencies = {
                    cardChildren: {
                        dependencyType: "child",
                        childGroups: ["premises"],
                        variableNames: ["matchGroup", "hidden", "text"],
                    },
                };
                stateValues.cardCompositeRanges.forEach((range, ind) => {
                    dependencies[`composite${ind}`] = {
                        dependencyType: "componentIdentity",
                        componentIdx: range.compositeIdx,
                    };
                });
                return dependencies;
            },
            definition({ dependencyValues, componentInfoObjects }) {
                const diagnostics = [];
                const keyPileOfGroup = new Map();
                const keyPileSizes = [];
                const textKeyPiles = new Map();

                const pileIndices = new Set();
                for (const [name, value] of Object.entries(dependencyValues)) {
                    if (
                        name.startsWith("composite") &&
                        value &&
                        componentInfoObjects.isInheritedComponentType({
                            inheritedComponentType: value.componentType,
                            baseComponentType: "pile",
                        })
                    ) {
                        pileIndices.add(value.componentIdx);
                    }
                }
                // The innermost pile whose range contains card `ind`, as
                // `<matching>` finds a premise's `<match>`. The `matchGroup`
                // a card was given is used only when it is in none of this
                // card sort's piles and that group is not one of them either
                // (a copy of the card sort): a card copied out of one of its
                // piles (`<card extend="$c" />` written outside it) is a
                // pile of its own, as where it is written says.
                const pileOf = (ind) =>
                    innermostRange(
                        dependencyValues.cardChildren.compositeReplacementRange,
                        ind,
                        pileIndices,
                    );
                const fallbackGroup = (card) => {
                    const group = card.stateValues.matchGroup;
                    return pileIndices.has(group) ? null : group;
                };

                const correctMatches = dependencyValues.cardChildren.map(
                    (card, ind) => {
                        if (card.stateValues.hidden) {
                            return [];
                        }
                        const group = pileOf(ind) ?? fallbackGroup(card);
                        let keyPile;
                        if (group === null || group === undefined) {
                            keyPileSizes.push(0);
                            keyPile = keyPileSizes.length;
                        } else {
                            keyPile = keyPileOfGroup.get(group);
                            if (keyPile === undefined) {
                                keyPileSizes.push(0);
                                keyPile = keyPileSizes.length;
                                keyPileOfGroup.set(group, keyPile);
                            }
                        }
                        keyPileSizes[keyPile - 1]++;

                        // White space collapsed as in the text shown to the
                        // reader (`premiseTexts`): "a  b" and "a b" look the
                        // same.
                        const text = (card.stateValues.text ?? "")
                            .replace(/\s+/g, " ")
                            .trim();
                        if (text !== "") {
                            if (!textKeyPiles.has(text)) {
                                textKeyPiles.set(text, new Set());
                            }
                            textKeyPiles.get(text).add(keyPile);
                        }
                        return [keyPile];
                    },
                );

                const numKeyPiles = keyPileSizes.length;
                if (
                    numKeyPiles > 0 &&
                    keyPileSizes.every((size) => size === 1)
                ) {
                    // Every card belongs alone: no `<pile>` with two cards.
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0244",
                        }),
                    );
                }
                if (
                    [...textKeyPiles.values()].some(
                        (keyPiles) => keyPiles.size > 1,
                    )
                ) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0248",
                        }),
                    );
                }

                return {
                    setValue: { correctMatches, numKeyPiles },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        // Each card's pile from the saved state, hidden cards included (see
        // `restorePileOfCard`). New pile numbers are chosen from this, never
        // from the view without the hidden cards, so a pile whose cards are
        // all hidden keeps its number for when they are shown again.
        stateVariableDefinitions.pileOfCard = {
            returnDependencies: () => ({
                matchState: {
                    dependencyType: "stateVariable",
                    variableName: "matchState",
                },
                numPremises: {
                    dependencyType: "stateVariable",
                    variableName: "numPremises",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        pileOfCard: restorePileOfCard(
                            dependencyValues.matchState,
                            dependencyValues.numPremises,
                        ),
                    },
                };
            },
        };

        // What `<matching>` calls the matched responses: for each card in the
        // order written, `[pile]`, or `[]` for a card in the pool or hidden.
        stateVariableDefinitions.matchedResponses = {
            description:
                "For each card, in the order written, a list with the number of the pile it is in, or an empty list if it is in no pile.",
            returnDependencies: () => ({
                pileOfCard: {
                    dependencyType: "stateVariable",
                    variableName: "pileOfCard",
                },
                activePremiseIndices: {
                    dependencyType: "stateVariable",
                    variableName: "activePremiseIndices",
                },
            }),
            definition({ dependencyValues }) {
                const { pileOfCard, activePremiseIndices } = dependencyValues;
                return {
                    setValue: {
                        matchedResponses: pileOfCard.map((pile, ind) =>
                            pile > 0 && activePremiseIndices.includes(ind + 1)
                                ? [pile]
                                : [],
                        ),
                    },
                };
            },
        };

        // `<matching>`'s renderer-facing slots, except that in open mode a
        // card's slot is matched to its pile number (there are no responses).
        const slotDefinition =
            stateVariableDefinitions.premiseSlotChildIndices.definition;
        stateVariableDefinitions.premiseSlotChildIndices.definition = function (
            args,
        ) {
            const result = slotDefinition(args);
            const { premiseOrder, matchedResponses } = args.dependencyValues;
            result.setValue.matchedResponseSlots = premiseOrder.map((p) => [
                ...(matchedResponses[p - 1] ?? []),
            ]);
            return result;
        };

        // The reader's piles, for the renderer: in pile-number order, each
        // with the display slots of its cards, in display order. Hidden cards
        // are left out, and so is a pile with only hidden cards.
        stateVariableDefinitions.piles = {
            forRenderer: true,
            additionalStateVariablesDefined: [
                {
                    variableName: "numPilesMade",
                    public: true,
                    description: "The number of piles the reader has made.",
                    shadowingInstructions: {
                        createComponentOfType: "integer",
                    },
                },
            ],
            returnDependencies: () => ({
                premiseOrder: {
                    dependencyType: "stateVariable",
                    variableName: "premiseOrder",
                },
                matchedResponses: {
                    dependencyType: "stateVariable",
                    variableName: "matchedResponses",
                },
            }),
            definition({ dependencyValues }) {
                const { premiseOrder, matchedResponses } = dependencyValues;
                const slotsByPile = new Map();
                premiseOrder.forEach((p, ind) => {
                    for (const pile of matchedResponses[p - 1] ?? []) {
                        if (!slotsByPile.has(pile)) {
                            slotsByPile.set(pile, []);
                        }
                        slotsByPile.get(pile).push(ind + 1);
                    }
                });
                const piles = [...slotsByPile.keys()]
                    .sort((a, b) => a - b)
                    .map((pile) => ({
                        pile,
                        cardSlots: slotsByPile.get(pile),
                    }));
                return {
                    setValue: { piles, numPilesMade: piles.length },
                };
            },
        };

        // The number of piles in the correct sorting, only with
        // `showNumPiles`; otherwise null.
        stateVariableDefinitions.numPilesHint = {
            forRenderer: true,
            returnDependencies: () => ({
                showNumPiles: {
                    dependencyType: "stateVariable",
                    variableName: "showNumPiles",
                },
                numKeyPiles: {
                    dependencyType: "stateVariable",
                    variableName: "numKeyPiles",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        numPilesHint: dependencyValues.showNumPiles
                            ? dependencyValues.numKeyPiles
                            : null,
                    },
                };
            },
        };

        stateVariableDefinitions.currentResponses = {
            description:
                "For each card, in the order written, the number of the pile it is in, or 0 if it is in no pile.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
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
                    currentResponses[arrayKey] =
                        globalDependencyValues.matchedResponses[
                            Number(arrayKey)
                        ]?.[0] ?? 0;
                }
                return { setValue: { currentResponses } };
            },
        };

        // Hidden cards take no part in grading.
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
                const { matchedResponses, correctMatches } = dependencyValues;
                const active = dependencyValues.activePremiseIndices;

                // The warning it may return ("noCards") is raised at load
                // by `numPremises`.
                const { credit } = calculateCardSortCredit({
                    studentPiles: groupIntoPiles(
                        active.map((p) => matchedResponses[p - 1]?.[0]),
                    ),
                    keyPiles: groupIntoPiles(
                        active.map((p) => correctMatches[p - 1]?.[0]),
                    ),
                    numCards: active.length,
                    matchPartial: dependencyValues.matchPartial,
                });
                return { setValue: { creditAchievedIfSubmit: credit } };
            },
        };

        // The cards to mark "Check this card" after Check Work, by authored
        // index, from the submitted piles only: the cards that were in a
        // pile and would have to move (`itemsToMove`, with its tie rule, so
        // the same piles always get the same marks). A card left in the
        // pool is never marked, nor a hidden one. Shown through `<matching>`'s
        // `itemFeedback`, which gates it.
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
                const active = dependencyValues.activePremiseIndices;
                if (submittedResponses.length !== correctMatches.length) {
                    return { setValue: { submittedItemsToCheck: [] } };
                }
                const submittedPile = (p) => {
                    const pile = submittedResponses[p - 1];
                    return Number.isInteger(pile) && pile > 0 ? pile : 0;
                };
                const { itemsToMove } = calculateCardSortCredit({
                    studentPiles: groupIntoPiles(
                        active.map((p) => submittedPile(p) || undefined),
                    ),
                    keyPiles: groupIntoPiles(
                        active.map((p) => correctMatches[p - 1]?.[0]),
                    ),
                    numCards: active.length,
                });
                return {
                    setValue: {
                        submittedItemsToCheck: itemsToMove
                            .map((ind) => active[ind])
                            .filter((p) => submittedPile(p) > 0),
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }

    /**
     * Write each card's pile (0 = the pool), in the order written, as the
     * saved `matchState`.
     */
    async _setPiles({
        pileOfCard,
        result,
        actionId,
        sourceInformation,
        skipRendererUpdate,
    }) {
        return await this._updateMatchState({
            nextMatched: pileOfCard.map((pile) => (pile > 0 ? [pile] : [])),
            result,
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    /**
     * The authored index of the card shown at display slot `premiseSlot`, if
     * that card is active. The page names cards only by slot.
     */
    async _activeCard(premiseSlot) {
        const premise = slotToIndex(
            premiseSlot,
            await this.stateValues.premiseOrder,
        );
        const active = await this.stateValues.activePremiseIndices;
        return active.includes(premise) ? premise : undefined;
    }

    /**
     * Put a card in a pile (`matched: true`) or back in the pool
     * (`matched: false`).
     *
     * The card is named by its display slot, `premiseSlot`, as in
     * `<matching>`; authored indices are not accepted. `pile` is the number
     * of a pile the reader can see, one some other shown card is in (not a
     * pile whose cards are all hidden), or `"new"` for a new pile, which
     * takes the smallest number no card uses (ignored for a card that is
     * already the only shown card in its pile). Any other `pile` is ignored,
     * and so is `responseSlot`: a card sort has no responses. A pile left
     * with no card is simply gone; no pile is renumbered. A request that
     * would change nothing is ignored.
     */
    async setMatch({
        premiseSlot,
        pile,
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
        const card = await this._activeCard(premiseSlot);
        if (card === undefined) {
            return;
        }

        const pileOfCard = [...(await this.stateValues.pileOfCard)];
        const current = pileOfCard[card - 1];
        let next;
        if (!matched) {
            next = 0;
        } else if (pile === "new") {
            // A card that is already the only shown card in its pile stays
            // where it is: a new pile would only renumber it.
            const matchedResponses = await this.stateValues.matchedResponses;
            if (
                current > 0 &&
                !matchedResponses.some(
                    (list, ind) => list[0] === current && ind !== card - 1,
                )
            ) {
                return;
            }
            next = smallestFreePile(pileOfCard, [card - 1]);
        } else if (
            Number.isInteger(pile) &&
            pile >= 1 &&
            (await this.stateValues.matchedResponses).some(
                (list, ind) => list[0] === pile && ind !== card - 1,
            )
        ) {
            next = pile;
        } else {
            return;
        }
        if (next === current) {
            return;
        }
        pileOfCard[card - 1] = next;

        return await this._setPiles({
            pileOfCard,
            result: { card, pile: next, matched },
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    /**
     * Drop a card on another card: put card `premiseSlot` in the pile of
     * card `ontoPremiseSlot`, or, if that card is in the pool, make a new
     * pile of the two, in one step. Both are display slots, as `setMatch`
     * takes.
     */
    async setMatchWith({
        premiseSlot,
        ontoPremiseSlot,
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
        const card = await this._activeCard(premiseSlot);
        const onto = await this._activeCard(ontoPremiseSlot);
        if (card === undefined || onto === undefined || card === onto) {
            return;
        }

        const pileOfCard = [...(await this.stateValues.pileOfCard)];
        let pile = pileOfCard[onto - 1];
        if (pile === 0) {
            pile = smallestFreePile(pileOfCard, [card - 1, onto - 1]);
            pileOfCard[onto - 1] = pile;
        } else if (pileOfCard[card - 1] === pile) {
            return;
        }
        pileOfCard[card - 1] = pile;

        return await this._setPiles({
            pileOfCard,
            result: { card, ontoCard: onto, pile },
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    async submitAnswer({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
        usesContainerAttempt = false,
    }) {
        // The response is each card's pile number; the text a grader reads
        // pairs it with the card's text.
        const cardTexts = await this.stateValues.premiseTexts;
        return await submitScoredComponentResponses({
            component: this,
            responseComponentType: "integer",
            describeResponse: (pile, ind) =>
                `${pile > 0 ? `pile ${pile}` : "no pile"}: ${cardTexts[ind] ?? ""}`,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            usesContainerAttempt,
        });
    }
}
