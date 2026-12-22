/**
 * A list item's marker (`./listItems.ts`), on flat DAST written by hand in
 * the form each core sends it, as the probe of both cores recorded it.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessFlatDast } from "@doenet/utils";
import { describeListItem, nativeMarker } from "./listItems";

/** A flat DAST of `elements`, each `[name, props, children ids]`, the
 * first at the root; ids are places in the list. */
function dast(
    elements: [string, Record<string, unknown>, number[]?][],
): HeadlessFlatDast {
    return {
        type: "root",
        children: [{ id: 0, annotation: "original" }],
        elements: elements.map(([name, props, children], id) => ({
            type: "element",
            name,
            attributes: {},
            children: (children ?? []).map((c) => ({
                id: c,
                annotation: "original",
            })),
            data: { id, props },
        })),
    } as unknown as HeadlessFlatDast;
}

function marker(d: HeadlessFlatDast, id: number) {
    return describeListItem(d, (d.elements as any)[id])?.marker;
}

describe("a list item's marker", () => {
    it("is the label the cells core sends", () => {
        const d = dast([
            ["ol", {}, [1]],
            ["li", { label: "2." }],
        ]);
        expect(marker(d, 1)).toBe("2.");
    });

    it("is the browser's on the JavaScript core: by the list's marker, else its level, at the item's place among those drawn", () => {
        const ol = (props: Record<string, unknown>) =>
            dast([
                [
                    "ol",
                    { numbered: true, level: 1, marker: null, ...props },
                    [1, 2, 3],
                ],
                ["li", {}],
                ["li", { hidden: true }],
                ["li", {}],
            ]);
        expect(marker(ol({}), 1)).toBe("1.");
        // A hidden item takes no place.
        expect(marker(ol({}), 3)).toBe("2.");
        expect(marker(ol({ marker: "a" }), 3)).toBe("b.");
        expect(marker(ol({ marker: "I" }), 3)).toBe("II.");
        expect(marker(ol({ marker: "A" }), 3)).toBe("B.");
        // A marker that is no style falls back to the level's.
        expect(marker(ol({ marker: "x" }), 3)).toBe("2.");
        // An ordered list that doesn't send `numbered` is numbered.
        expect(marker(ol({ numbered: undefined }), 1)).toBe("1.");
        expect(marker(ol({ level: 2 }), 1)).toBe("a.");
        expect(marker(ol({ level: 3 }), 3)).toBe("ii.");
        const ul = (props: Record<string, unknown>) =>
            dast([
                [
                    "ul",
                    { numbered: false, level: 1, marker: null, ...props },
                    [1],
                ],
                ["li", {}],
            ]);
        expect(marker(ul({}), 1)).toBe("•");
        expect(marker(ul({ level: 2 }), 1)).toBe("◦");
        expect(marker(ul({ marker: "square" }), 1)).toBe("▪");
        expect(marker(ul({ marker: "SQUARE" }), 1)).toBe("▪");
        // Around again after the last style of a level.
        expect(marker(ol({ level: 6 }), 1)).toBe("1.");
        expect(marker(ul({ level: 4 }), 1)).toBe("•");
    });

    it("takes no place for text or another element between items, reads a decorated marker by its first character, and falls back for a marker that is no bullet", () => {
        const d = dast([
            ["ol", { numbered: true, level: 1, marker: "a)" }, [1, 2, 3]],
            ["li", {}],
            ["p", {}],
            ["li", {}],
        ]);
        (d.elements as any)[0].children.splice(1, 0, "text");
        expect(marker(d, 3)).toBe("b.");
        const ul = dast([
            ["ul", { numbered: false, level: 2, marker: "lower-greek" }, [1]],
            ["li", {}],
        ]);
        expect(marker(ul, 1)).toBe("◦");
    });

    it("is none for an item outside a list, and nothing is described for another element", () => {
        const d = dast([
            ["p", {}, [1]],
            ["li", {}],
        ]);
        expect(marker(d, 1)).toBe("");
        expect(marker(d, 0)).toBeUndefined();
    });

    it("writes the browser's markers", () => {
        expect(nativeMarker("lower-alpha", 27)).toBe("aa.");
        expect(nativeMarker("upper-roman", 14)).toBe("XIV.");
    });
});
