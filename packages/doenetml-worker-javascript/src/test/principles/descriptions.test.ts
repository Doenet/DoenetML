/**
 * The description a component is drawn with (`./descriptions.ts`), on
 * flat DAST written by hand in the form the JavaScript core sends it, and
 * what a component is named by, in the form each core sends it.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessFlatDast } from "@doenet/utils";
import { describeCorrectness } from "./correctness";
import { rendersDifferences } from "./graphics";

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
    it("is the text of its description child, for an image and an input", () => {
        for (const name of ["image", "mathInput"]) {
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

/** Props as the JavaScript core sends them. */
const JS_INPUT = {
    labelPosition: "start",
    hidden: false,
    label: "",
    labelHasLatex: false,
    labelFromParent: false,
    labelForGraph: "",
    labelChildInd: -1,
    submitLabel: "",
    externalLabelRendererIds: [],
};
/** Props as the cells core sends them. */
const CELLS_INPUT = {
    label: "",
    labelHasLatex: false,
    labelPosition: "start",
};

describe("what a component is named by", () => {
    it("is its short description, its spaces collapsed, an empty one apart from one not sent", () => {
        for (const [name, props] of [
            ["textInput", JS_INPUT],
            ["mathInput", CELLS_INPUT],
            ["chart", { decorative: false, xLabel: "", yLabel: "" }],
            ["image", { source: "a.png" }],
        ] as const) {
            const named = dast([
                [name, { ...props, shortDescription: "Name" }],
            ]);
            expect(
                describeCorrectness(named, (named.elements as any)[0]),
            ).toMatchObject({ kind: name, shortDescription: "Name" });
            const empty = dast([[name, { ...props, shortDescription: "" }]]);
            const got = describeCorrectness(empty, (empty.elements as any)[0])!;
            expect(got).toMatchObject({ shortDescription: "" });
            expect(
                rendersDifferences({ shortDescription: "Name" }, got),
            ).toEqual(['shortDescription is "", expected "Name"']);
            // A blank one names nothing, as a browser reads it.
            const blank = dast([
                [name, { ...props, shortDescription: "  A\n  cat " }],
            ]);
            expect(
                describeCorrectness(blank, (blank.elements as any)[0]),
            ).toMatchObject({ shortDescription: "A cat" });
            const spaces = dast([
                [name, { ...props, shortDescription: "   " }],
            ]);
            expect(
                describeCorrectness(spaces, (spaces.elements as any)[0]),
            ).toMatchObject({ shortDescription: "" });
            const unsent = dast([[name, { ...props }]]);
            const none = describeCorrectness(
                unsent,
                (unsent.elements as any)[0],
            )!;
            expect(rendersDifferences({ shortDescription: "" }, none)).toEqual([
                'shortDescription is not sent, expected ""',
            ]);
        }
    });

    it("says whether a graph, an image and a chart are decorative, false when not sent", () => {
        // The JavaScript core sends `decorative`; the cells core sends a
        // chart none.
        const js = dast([
            ["chart", { decorative: true, shortDescription: "" }],
        ]);
        expect(describeCorrectness(js, (js.elements as any)[0])).toMatchObject({
            decorative: true,
        });
        const cells = dast([["chart", { shortDescription: "" }]]);
        expect(
            describeCorrectness(cells, (cells.elements as any)[0]),
        ).toMatchObject({ decorative: false });
        const image = dast([
            ["image", { decorative: true, shortDescription: "" }],
        ]);
        expect(
            describeCorrectness(image, (image.elements as any)[0]),
        ).toMatchObject({ decorative: true });
        // An input can't be decorative: a check of it says so.
        const input = dast([
            ["textInput", { ...JS_INPUT, shortDescription: "" }],
        ]);
        expect(
            rendersDifferences(
                { decorative: false },
                describeCorrectness(input, (input.elements as any)[0])!,
            ),
        ).toEqual(["it is drawn as a textInput, which has no decorative"]);
    });

    it("is an answer's first input's, in either core's shape", () => {
        // The JavaScript core: the input it makes, then its label.
        const js = dast([
            ["answer", { hidden: false, label: "L" }, [1, 2]],
            [
                "mathInput",
                { ...JS_INPUT, label: "L", shortDescription: "Speed" },
            ],
            ["label", { maskLabel: false }, ["L"]],
        ]);
        expect(describeCorrectness(js, (js.elements as any)[0])).toMatchObject({
            kind: "answer",
            shortDescription: "Speed",
        });
        // The cells core: the input alone.
        const cells = dast([
            ["answer", { submitLabel: "Check Work" }, [1]],
            ["textInput", { ...CELLS_INPUT, shortDescription: "Word" }],
        ]);
        expect(
            describeCorrectness(cells, (cells.elements as any)[0]),
        ).toMatchObject({ shortDescription: "Word" });
        // The first input's, with two.
        const two = dast([
            ["answer", {}, [1, 2]],
            ["mathInput", { ...JS_INPUT, shortDescription: "" }],
            ["mathInput", { ...JS_INPUT, shortDescription: "Second" }],
        ]);
        expect(
            describeCorrectness(two, (two.elements as any)[0]),
        ).toMatchObject({
            shortDescription: "",
        });
        // With no input, none is sent.
        const none = dast([["answer", {}]]);
        expect(
            rendersDifferences(
                { shortDescription: "" },
                describeCorrectness(none, (none.elements as any)[0])!,
            ),
        ).toEqual(['shortDescription is not sent, expected ""']);
    });

    it("names each box of a matrix input and a fraction input, in either core's shape", () => {
        // The JavaScript core: a box per entry, each with its own name.
        const jsMatrix = dast([
            ["matrixInput", { ...JS_INPUT, shortDescription: "M" }, [1, 2]],
            ["_matrixComponentInput", { shortDescription: "row 1, column 1" }],
            ["_matrixComponentInput", { shortDescription: "row 1, column 2" }],
        ]);
        expect(
            describeCorrectness(jsMatrix, (jsMatrix.elements as any)[0]),
        ).toMatchObject({ kind: "matrixInput", boxesNamed: true });
        const jsFraction = dast([
            ["fractionInput", { ...JS_INPUT, shortDescription: "F" }, [1, 2]],
            ["_fractionInputComponent", { shortDescription: "numerator" }],
            ["_fractionInputComponent", { shortDescription: "denominator" }],
        ]);
        expect(
            describeCorrectness(jsFraction, (jsFraction.elements as any)[0]),
        ).toMatchObject({ kind: "fractionInput", boxesNamed: true });
        // The cells core: a math input per box, in a span per row, unnamed.
        const cellsMatrix = dast([
            ["matrixInput", { ...CELLS_INPUT, shortDescription: "" }, [1]],
            ["span", {}, [2, 3]],
            ["mathInput", { ...CELLS_INPUT, shortDescription: "" }],
            ["mathInput", { ...CELLS_INPUT, shortDescription: "" }],
        ]);
        expect(
            describeCorrectness(cellsMatrix, (cellsMatrix.elements as any)[0]),
        ).toMatchObject({ boxesNamed: false });
        // Named, in a span per row, is named.
        const named = dast([
            ["matrixInput", { ...CELLS_INPUT, shortDescription: "" }, [1]],
            ["span", {}, [2, 3]],
            ["mathInput", { ...CELLS_INPUT, shortDescription: "a" }],
            ["mathInput", { ...CELLS_INPUT, shortDescription: "b" }],
        ]);
        expect(
            describeCorrectness(named, (named.elements as any)[0]),
        ).toMatchObject({ boxesNamed: true });
        // Two boxes named alike don't each have a name of their own.
        const alike = dast([
            ["fractionInput", { ...JS_INPUT, shortDescription: "F" }, [1, 2]],
            ["_fractionInputComponent", { shortDescription: "part" }],
            ["_fractionInputComponent", { shortDescription: "part" }],
        ]);
        expect(
            describeCorrectness(alike, (alike.elements as any)[0]),
        ).toMatchObject({ boxesNamed: false });
        // Another input has no boxes.
        const other = dast([
            ["mathInput", { ...JS_INPUT, shortDescription: "" }],
        ]);
        expect(
            describeCorrectness(other, (other.elements as any)[0]),
        ).not.toHaveProperty("boxesNamed");
    });
});
