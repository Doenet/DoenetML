/**
 * The description a component is drawn with (`./descriptions.ts`), on
 * flat DAST written by hand in the form the JavaScript core sends it.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessFlatDast } from "@doenet/utils";
import { describeCorrectness } from "./correctness";

function dast(
    elements: [string, Record<string, unknown>, (number | string)[]?][],
): HeadlessFlatDast {
    return {
        type: "root",
        children: [{ id: 0, annotation: "original" }],
        elements: elements.map(([name, props, children], id) => ({
            type: "element",
            name,
            attributes: {},
            children: (children ?? []).map((c) =>
                typeof c === "string" ? c : { id: c, annotation: "original" },
            ),
            data: { id, props },
        })),
    } as unknown as HeadlessFlatDast;
}

describe("a component's description", () => {
    it("is the text of its description child, for an image, a graph and an input", () => {
        for (const name of ["image", "graph", "mathInput"]) {
            const d = dast([
                [name, {}, [1]],
                ["description", {}, [2]],
                ["p", {}, ["A long  description"]],
            ]);
            expect(
                describeCorrectness(d, (d.elements as any)[0]),
            ).toMatchObject({ description: "A long description" });
        }
    });

    it("is no field of an input with none, so an input's other checks are unchanged", () => {
        const d = dast([["mathInput", {}]]);
        expect(
            describeCorrectness(d, (d.elements as any)[0]),
        ).not.toHaveProperty("description");
    });

    it("is an answer's input's, where the JavaScript core moves it", () => {
        const d = dast([
            ["answer", {}, ["\n  ", 1]],
            ["mathInput", {}, [2]],
            ["description", {}, ["Use m/s."]],
        ]);
        expect(describeCorrectness(d, (d.elements as any)[0])).toMatchObject({
            kind: "answer",
            description: "Use m/s.",
        });
        // On the answer itself, when no input has one.
        const own = dast([
            ["answer", {}, [1, 2]],
            ["mathInput", {}],
            ["description", {}, ["Own."]],
        ]);
        expect(
            describeCorrectness(own, (own.elements as any)[0]),
        ).toMatchObject({
            description: "Own.",
        });
        const none = dast([["answer", {}]]);
        expect(
            describeCorrectness(none, (none.elements as any)[0]),
        ).not.toHaveProperty("description");
    });

    it("is empty when none is sent", () => {
        const d = dast([["image", {}]]);
        // With its layout fields (`./layout.test.ts`).
        expect(describeCorrectness(d, (d.elements as any)[0])).toMatchObject({
            kind: "image",
            description: "",
        });
    });
});
