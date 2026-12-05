import { describe, expect, it } from "vitest";
import {
    cardTextOf,
    type MatchingSVs,
    numCardsInPool,
    openMoveMessage,
    type PendingMove,
    type PileInfo,
    pileNameOf,
    submitMessage,
    truncateText,
} from "./matchingOpenSort";

/** A translator that renders each message's English fallback. */
function t(_key: string, _args?: unknown, fallback?: string) {
    return fallback ?? "";
}

function svs(overrides: Partial<MatchingSVs> = {}): MatchingSVs {
    return {
        hidden: false,
        disabled: false,
        fixed: false,
        label: "",
        labelHasLatex: false,
        shortDescription: "",
        descriptionChildInd: -1,
        premiseSlotChildIndices: [0, 1, 2, 3],
        responseSlotChildIndices: [],
        activePremiseSlots: [1, 2, 3, 4],
        activeResponseSlots: [],
        premiseSlotTexts: ["apple", "banana", "", "granite"],
        responseSlotTexts: [],
        matchedResponseSlots: [[], [], [], []],
        allowMultipleMatches: false,
        premisesLabel: "Cards",
        responsesLabel: "Piles",
        justSubmitted: false,
        colorCorrectness: true,
        openSort: true,
        piles: [],
        ...overrides,
    };
}

function pending(overrides: Partial<PendingMove>): PendingMove {
    return {
        card: 1,
        from: 0,
        pilesBefore: [],
        expires: Date.now() + 5000,
        ...overrides,
    };
}

describe("matching open mode helpers", () => {
    it("cuts long card text at 40 characters", () => {
        expect(truncateText("short")).toBe("short");
        const forty = "a".repeat(40);
        expect(truncateText(forty)).toBe(forty);
        const cut = truncateText("b".repeat(41));
        expect(Array.from(cut)).toHaveLength(40);
        expect(cut.endsWith("…")).toBe(true);
        // characters, not UTF-16 units
        expect(Array.from(truncateText("\u{1D465}".repeat(45)))).toHaveLength(
            40,
        );
    });

    it("names a card with no text by its number", () => {
        expect(cardTextOf(svs(), 1, t)).toBe("apple");
        expect(cardTextOf(svs(), 3, t)).toBe("card 3");
        // the number is the card's place among the cards shown
        expect(cardTextOf(svs({ activePremiseSlots: [1, 3, 4] }), 3, t)).toBe(
            "card 2",
        );
    });

    it("names a pile by its number and first card", () => {
        const one: PileInfo = { pile: 2, cardSlots: [4] };
        const three: PileInfo = { pile: 5, cardSlots: [3, 1, 2] };
        expect(pileNameOf(svs(), one, t)).toBe("Pile 2: granite");
        expect(pileNameOf(svs(), three, t)).toBe("Pile 5: card 3 and 2 more");
    });

    it("waits for the worker before announcing a move", () => {
        // nothing has changed yet
        expect(openMoveMessage(svs(), pending({ card: 1 }), t)).toBe(null);
    });

    it("announces a new pile with the number the worker chose", () => {
        const after = svs({ piles: [{ pile: 3, cardSlots: [1] }] });
        expect(
            openMoveMessage(
                after,
                pending({ card: 1, pilesBefore: [1, 2] }),
                t,
            ),
        ).toBe("apple put in a new pile, Pile 3.");
    });

    it("announces a drop on a card in the pool as a new pile of both", () => {
        const after = svs({ piles: [{ pile: 1, cardSlots: [1, 2] }] });
        expect(
            openMoveMessage(
                after,
                pending({ card: 2, onto: 1, ontoFrom: 0 }),
                t,
            ),
        ).toBe("banana and apple put in a new pile, Pile 1.");
    });

    it("announces a move into a pile, and a pile left empty", () => {
        const after = svs({ piles: [{ pile: 2, cardSlots: [1, 4] }] });
        expect(
            openMoveMessage(
                after,
                pending({ card: 1, from: 1, pilesBefore: [1, 2] }),
                t,
            ),
        ).toBe(
            "apple put in Pile 2: apple and 1 more. Pile 1 is empty and was removed.",
        );
    });

    it("announces a card returned to the pool", () => {
        const after = svs({ piles: [{ pile: 1, cardSlots: [2] }] });
        expect(
            openMoveMessage(
                after,
                pending({ card: 1, from: 1, pilesBefore: [1] }),
                t,
            ),
        ).toBe("apple returned to Cards.");
    });

    it("counts the cards in the pool and says so after Check Work", () => {
        const placed = svs({
            piles: [{ pile: 1, cardSlots: [1, 2] }],
            justSubmitted: true,
            numItemFeedback: 1,
            itemFeedback: [2],
        });
        expect(numCardsInPool(placed)).toBe(2);
        expect(submitMessage(placed, t)).toBe(
            "2 cards are not in a pile. 1 cards are marked Check this card.",
        );
        expect(
            submitMessage(
                svs({ openSort: false, numItemFeedback: 2, piles: undefined }),
                t,
            ),
        ).toBe("2 items are marked Check this item.");
        expect(submitMessage(svs({ openSort: false }), t)).toBe("");
    });
});
