import Group from "./Group";
import Match from "./Match";
import { codedDiagnostic } from "../utils/diagnostics";

/**
 * A pile of the answer key of a `<cardSort>`: the `<card>`s in it belong
 * together. A card written outside any pile belongs alone.
 *
 * Like the `<match>` it extends, a `<pile>` is a composite replaced by its
 * own cards, so the `<cardSort>` sees (and renders) them as its children.
 * The card sort builds its key from each pile's replacement range, which
 * also holds cards made inside the pile by another composite. Each card
 * written directly in the pile is also tagged with a `matchGroup` (the
 * pile's component index), which a copy of the card sort keeps. A pile is
 * never shown to the reader: the reader makes their own, unlabeled piles.
 */
export default class Pile extends Match {
    static componentType = "pile";

    static componentDocs = {
        summary:
            "Groups the `<card>`s that belong together in the answer key of a `<cardSort>`",
        docsSlug: "cardSort",
    };

    static additionalSchemaChildren = ["card"];

    static async createSerializedReplacements(args) {
        // Group's expansion, not Match's: a pile tags cards only, and has no
        // response to count.
        const result = await Group.createSerializedReplacements.call(
            this,
            args,
        );
        const { component, componentInfoObjects } = args;
        const matchGroup = component.componentIdx;
        const diagnostics = [...(result.diagnostics ?? [])];

        const isType = (repl, baseComponentType) =>
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: repl.componentType,
                baseComponentType,
            });
        const where = {
            position: component.position,
            sourceDoc: component.sourceDoc,
        };

        let numCards = 0;
        // A composite (a `<repeat>`, `<group>`, `<conditionalContent>`, a
        // reference) may make cards; the `<cardSort>` finds them by this
        // pile's replacement range, so it is neither "not a card" nor a
        // reason to call the pile empty.
        let sawComposite = false;
        let sawNonCard = false;
        let sawPile = false;
        let sawResponse = false;
        for (const repl of result.replacements ?? []) {
            if (typeof repl !== "object" || repl === null) {
                if (typeof repl === "string" && repl.trim() !== "") {
                    sawNonCard = true;
                }
                continue;
            }
            if (isType(repl, "card")) {
                numCards++;
                repl.attributes = {
                    ...(repl.attributes ?? {}),
                    matchGroup: {
                        type: "primitive",
                        name: "matchGroup",
                        primitive: { type: "number", value: matchGroup },
                    },
                };
            } else if (isType(repl, "pile")) {
                sawPile = true;
            } else if (isType(repl, "response")) {
                sawResponse = true;
            } else if (isType(repl, "_composite")) {
                sawComposite = true;
            } else {
                sawNonCard = true;
            }
        }

        if (sawPile) {
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0247",
                    ...where,
                }),
            );
        }
        if (sawResponse) {
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0250",
                    ...where,
                }),
            );
        }
        if (sawNonCard) {
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0246",
                    ...where,
                }),
            );
        }
        // A pile that is not rendered has no replacements; it is not empty.
        if (
            numCards === 0 &&
            !sawComposite &&
            !sawPile &&
            (await component.stateValues.rendered)
        ) {
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0245",
                    ...where,
                }),
            );
        }

        return { ...result, diagnostics };
    }
}
