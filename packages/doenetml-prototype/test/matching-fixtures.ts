/**
 * Hand-written flat DAST for `<matching>` and `<cardSort>`, which the cells
 * core does not have yet (#3349), in the shape the matching renderer reads
 * (the current viewer's state variables), and a stand-in for the core's
 * `setMatch`, `clearMatches` and `submitAnswer` that answers with the
 * element updates the viewer's store takes (`{ [id]: { changedState } }`).
 */

type FlatElement = {
    type: "element";
    name: string;
    attributes: Record<string, unknown>;
    children: ({ id: number; annotation: "original" } | string)[];
    data: { id: number; props: Record<string, any>; action_names?: string[] };
};

const ref = (id: number) => ({ id, annotation: "original" as const });

function element(
    id: number,
    name: string,
    children: FlatElement["children"],
    props: Record<string, any> = {},
): FlatElement {
    return {
        type: "element",
        name,
        attributes: {},
        children,
        data: { id, props: { hidden: false, disabled: false, ...props } },
    };
}

/** The matching element's id; the document is 0. */
export const MATCHING_ID = 1;

const common = {
    fixed: false,
    disabledOriginal: false,
    submitLabel: "Check Work",
    showCorrectness: true,
    colorCorrectness: true,
    creditAchieved: 0,
    justSubmitted: false,
    numIncorrectSubmissions: 0,
    numAttemptsLeft: null,
    labelHasLatex: false,
    shortDescription: "",
    descriptionChildInd: -1,
    itemFeedback: [],
    showCheckWork: true,
    allowMultipleMatches: false,
};

/** A document holding one matching (`responses`) or card sort (`piles`). */
export function matchingDocument(
    spec:
        | { label?: string; matches: [premise: string, response: string][] }
        | { label?: string; piles: string[][] },
) {
    const elements: (FlatElement | null)[] = [];
    const matchingChildren: FlatElement["children"] = [];
    let nextId = MATCHING_ID + 1;
    const add = (name: string, children: FlatElement["children"]) => {
        const id = nextId++;
        elements[id] = element(id, name, children);
        matchingChildren.push(ref(id));
        return matchingChildren.length - 1;
    };
    if (spec.label !== undefined) {
        add("label", [spec.label]);
    }

    let props: Record<string, any>;
    let correct: number[][];
    if ("matches" in spec) {
        const premises = spec.matches.map(([p]) => add("premise", [p]));
        const responses = spec.matches.map(([, r]) => add("response", [r]));
        const n = spec.matches.length;
        const slots = spec.matches.map((_, i) => i + 1);
        props = {
            premisesLabel: "Items",
            responsesLabel: "Matches",
            numPremises: n,
            numResponses: n,
            premiseSlotChildIndices: premises,
            responseSlotChildIndices: responses,
            activePremiseSlots: slots,
            activeResponseSlots: slots,
            premiseSlotTexts: spec.matches.map(([p]) => p),
            responseSlotTexts: spec.matches.map(([, r]) => r),
            matchedResponseSlots: slots.map(() => []),
        };
        correct = slots.map((s) => [s]);
    } else {
        const cards = spec.piles.flat();
        const indices = cards.map((c) => add("card", [c]));
        const slots = cards.map((_, i) => i + 1);
        props = {
            openSort: true,
            premisesLabel: "Cards",
            responsesLabel: "Piles",
            poolLabel: "Cards",
            pilesLabel: "Piles",
            numPremises: cards.length,
            numResponses: 0,
            premiseSlotChildIndices: indices,
            responseSlotChildIndices: [],
            activePremiseSlots: slots,
            activeResponseSlots: [],
            premiseSlotTexts: cards,
            responseSlotTexts: [],
            matchedResponseSlots: slots.map(() => []),
            piles: [],
            numPilesHint: null,
        };
        let first = 1;
        correct = spec.piles.map((pile) => {
            const group = pile.map((_, i) => first + i);
            first += pile.length;
            return group;
        });
    }
    elements[MATCHING_ID] = element(
        MATCHING_ID,
        "openSort" in props ? "cardSort" : "matching",
        matchingChildren,
        { ...common, label: spec.label ?? "", ...props },
    );
    elements[0] = element(0, "document", [ref(MATCHING_ID)]);

    const flat = {
        type: "root" as const,
        children: [ref(0)],
        elements: Array.from(elements, (e) => e ?? null),
        warnings: [],
    };
    return { flat, core: fakeCore(props, correct) };
}

/** The core's matching actions on the element's props: each returns the
 * props it changed, as element updates. */
function fakeCore(initial: Record<string, any>, correct: number[][]) {
    let props = structuredClone(initial);
    const update = (changed: Record<string, any>) => {
        props = { ...props, ...changed };
        return { [MATCHING_ID]: { changedState: changed } };
    };
    const matched = () =>
        props.matchedResponseSlots.map((m: number[]) => [...m]);

    return {
        dispatch(action: { actionName: string; args?: Record<string, any> }) {
            const args = action.args ?? {};
            switch (action.actionName) {
                case "setMatch": {
                    const slots = matched();
                    const p = args.premiseSlot - 1;
                    if (props.openSort) {
                        const piles = structuredClone(props.piles) as {
                            pile: number;
                            cardSlots: number[];
                        }[];
                        for (const pile of piles) {
                            pile.cardSlots = pile.cardSlots.filter(
                                (c) => c !== args.premiseSlot,
                            );
                        }
                        if (args.pile === "new") {
                            piles.push({
                                pile: piles.length + 1,
                                cardSlots: [args.premiseSlot],
                            });
                        } else {
                            piles[args.pile - 1]?.cardSlots.push(
                                args.premiseSlot,
                            );
                        }
                        return update({
                            piles: piles.filter(
                                (pile) => pile.cardSlots.length,
                            ),
                            justSubmitted: false,
                        });
                    }
                    slots[p] = args.matched ? [args.responseSlot] : [];
                    return update({
                        matchedResponseSlots: slots,
                        justSubmitted: false,
                    });
                }
                case "clearMatches":
                    return update({
                        matchedResponseSlots: props.matchedResponseSlots.map(
                            () => [],
                        ),
                        ...(props.openSort ? { piles: [] } : {}),
                        justSubmitted: false,
                    });
                case "submitAnswer": {
                    const right = props.openSort
                        ? correct.filter((group) =>
                              props.piles.some(
                                  (pile: { cardSlots: number[] }) =>
                                      pile.cardSlots.length === group.length &&
                                      group.every((c) =>
                                          pile.cardSlots.includes(c),
                                      ),
                              ),
                          ).length
                        : correct.filter(
                              (want, i) =>
                                  props.matchedResponseSlots[i].join() ===
                                  want.join(),
                          ).length;
                    return update({
                        justSubmitted: true,
                        creditAchieved: right / correct.length,
                    });
                }
                default:
                    return {};
            }
        },
    };
}
