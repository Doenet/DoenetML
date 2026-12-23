/**
 * The current viewer's `utils/matchingOpenSort.ts`, unchanged.
 *
 * The parts of the `<matching>` renderer that are plain functions of its
 * state: the open mode's (`<cardSort>`) pile names and announcements, and
 * what is announced after Check Work.
 */

export interface MatchingSVs {
    [key: string]: any;
    hidden: boolean;
    disabled: boolean;
    fixed: boolean;
    label: string;
    labelHasLatex: boolean;
    shortDescription: string;
    descriptionChildInd: number;
    /*
     * Items are known by display slot only: premise slot `s` is the premise
     * shown at position `s` of the shuffled left column, and likewise for
     * responses. The renderer is never told the order the items were written
     * in, which pairs them (a `<match>` holds its premise and response
     * together). Each list below is indexed by slot (at `slot - 1`).
     */
    premiseSlotChildIndices: number[];
    responseSlotChildIndices: number[];
    /** The slots of the items not hidden, in display order. */
    activePremiseSlots: number[];
    activeResponseSlots: number[];
    premiseSlotTexts: string[];
    responseSlotTexts: string[];
    /** For each premise slot, the response slots it is matched to. */
    matchedResponseSlots: number[][];
    allowMultipleMatches: boolean;
    premisesLabel: string;
    responsesLabel: string;
    justSubmitted: boolean;
    colorCorrectness: boolean;
    /** Premise slots to mark "Check this item/card" after Check Work. */
    itemFeedback?: number[];
    numItemFeedback?: number;
    /**
     * Open mode (`<cardSort>`): the premises are cards, and instead of
     * responses the right column shows the reader's piles.
     */
    openSort?: boolean;
    /** Open mode: the piles in pile-number order, cards in display order. */
    piles?: PileInfo[];
    /** Open mode: the number of piles in the correct sorting, if shown. */
    numPilesHint?: number | null;
}

/** A pile of an open sort: its number and the slots of its cards. */
export type PileInfo = { pile: number; cardSlots: number[] };

/**
 * An open-mode move waiting for the worker, so that it can be announced with
 * the pile number the worker chose.
 */
export type PendingMove = {
    card: number;
    /** The card's pile before the move (0: the pool). */
    from: number;
    /** For a drop on another card: that card and its pile before the move. */
    onto?: number;
    ontoFrom?: number;
    /** The pile numbers in use before the move. */
    pilesBefore: number[];
    expires: number;
};

/** The translator these use (`useT()`'s, or a stand-in in a test). */
export type Translate = (
    key: string,
    args?: Record<string, string | number>,
    fallback?: string,
) => string;

/** `text` cut to at most `max` characters, with an ellipsis if cut. */
export function truncateText(text: string, max = 40): string {
    const chars = Array.from(text);
    if (chars.length <= max) {
        return text;
    }
    return (
        chars
            .slice(0, max - 1)
            .join("")
            .trimEnd() + "\u2026"
    );
}

/** For each card slot in a pile, its pile number. */
export function pileOfSlots(piles: PileInfo[]): Map<number, number> {
    const result = new Map<number, number>();
    for (const { pile, cardSlots } of piles) {
        for (const slot of cardSlots) {
            result.set(slot, pile);
        }
    }
    return result;
}

/**
 * The plain text that names the card at `slot` in open mode; a card with no
 * text is named by the number on its badge.
 */
export function cardTextOf(
    SVs: MatchingSVs,
    slot: number,
    t: Translate,
): string {
    const text = SVs.premiseSlotTexts[slot - 1]?.trim();
    if (text) {
        return text;
    }
    const number = SVs.activePremiseSlots.indexOf(slot) + 1;
    return t("cardsort-card-fallback", { number }, `card ${number}`);
}

/** "Pile 2: 2x+6 and 2 more": a pile named by its number and first card. */
export function pileNameOf(
    SVs: MatchingSVs,
    pile: PileInfo,
    t: Translate,
): string {
    const card = truncateText(cardTextOf(SVs, pile.cardSlots[0], t));
    const more = pile.cardSlots.length - 1;
    return t(
        "cardsort-pile-name",
        { number: pile.pile, card, more },
        more > 0
            ? `Pile ${pile.pile}: ${card} and ${more} more`
            : `Pile ${pile.pile}: ${card}`,
    );
}

/**
 * The announcement for an open-mode move once the worker has made it, or
 * `null` while the piles still show the state before the move.
 */
export function openMoveMessage(
    SVs: MatchingSVs,
    pending: PendingMove,
    t: Translate,
): string | null {
    const piles = SVs.piles ?? [];
    const pileOf = pileOfSlots(piles);
    const now = pileOf.get(pending.card) ?? 0;
    const ontoNow =
        pending.onto === undefined
            ? undefined
            : (pileOf.get(pending.onto) ?? 0);
    if (now === pending.from && ontoNow === pending.ontoFrom) {
        return null;
    }
    const card = cardTextOf(SVs, pending.card, t);
    let message: string;
    if (now === 0) {
        const list = SVs.premisesLabel;
        message = t(
            "cardsort-announce-returned",
            { card, list },
            `${card} returned to ${list}.`,
        );
    } else if (pending.onto !== undefined && pending.ontoFrom === 0) {
        const onto = cardTextOf(SVs, pending.onto, t);
        message = t(
            "cardsort-announce-new-pile-with",
            { card, onto, number: now },
            `${card} and ${onto} put in a new pile, Pile ${now}.`,
        );
    } else if (!pending.pilesBefore.includes(now)) {
        message = t(
            "cardsort-announce-new-pile",
            { card, number: now },
            `${card} put in a new pile, Pile ${now}.`,
        );
    } else {
        const pileInfo = piles.find((p) => p.pile === now);
        const pile = pileInfo ? pileNameOf(SVs, pileInfo, t) : `Pile ${now}`;
        message = t(
            "cardsort-announce-moved",
            { card, pile },
            `${card} put in ${pile}.`,
        );
    }
    if (
        pending.from > 0 &&
        pending.from !== now &&
        !piles.some((p) => p.pile === pending.from)
    ) {
        message +=
            " " +
            t(
                "cardsort-announce-pile-removed",
                { number: pending.from },
                `Pile ${pending.from} is empty and was removed.`,
            );
    }
    return message;
}

/** The number of shown cards in no pile (open mode). */
export function numCardsInPool(SVs: MatchingSVs): number {
    const pileOf = pileOfSlots(SVs.piles ?? []);
    return SVs.activePremiseSlots.filter((slot) => !pileOf.has(slot)).length;
}

/**
 * What is announced after Check Work: in open mode how many cards are in no
 * pile, and how many items are marked for another look.
 */
export function submitMessage(SVs: MatchingSVs, t: Translate): string {
    const parts: string[] = [];
    if (SVs.openSort) {
        const count = numCardsInPool(SVs);
        if (count > 0) {
            parts.push(
                t(
                    "cardsort-not-placed",
                    { count },
                    `Cards not in a pile: ${count}.`,
                ),
            );
        }
    }
    const count = SVs.numItemFeedback ?? 0;
    if (count > 0) {
        parts.push(
            SVs.openSort
                ? t(
                      "cardsort-feedback-summary",
                      { count },
                      `Cards marked Check this card: ${count}.`,
                  )
                : t(
                      "matching-feedback-summary",
                      { count },
                      `Items marked Check this item: ${count}.`,
                  ),
        );
    }
    return parts.join(" ");
}
