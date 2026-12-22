import Premise from "./Premise";

/**
 * A card of a `<cardSort>`: the reader sorts the cards into piles of their
 * own making. The cards written inside one `<pile>` belong together; a card
 * written outside any pile belongs alone, in a pile of its own.
 *
 * A card is a `<premise>` without the `matches` attribute, so the card sort
 * handles it with `<matching>`'s code: shown, shuffled, hidden and named
 * (with a random DOM id, `hidesAuthoredOrder`) the same way.
 */
export default class Card extends Premise {
    static componentType = "card";

    static componentDocs = {
        summary:
            "A card of a `<cardSort>`, which the reader puts in a pile with the cards it belongs with",
        docsSlug: "cardSort",
    };

    static createAttributesObject() {
        const attributes = super.createAttributesObject();
        delete attributes.matches;
        return attributes;
    }

    static returnStateVariableDefinitions() {
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        // No `matches` attribute: a card's pile-mates come from its `<pile>`.
        stateVariableDefinitions.matchesComponentIndices = {
            returnDependencies: () => ({}),
            definition: () => ({
                setValue: { matchesComponentIndices: [] },
            }),
        };

        return stateVariableDefinitions;
    }
}
