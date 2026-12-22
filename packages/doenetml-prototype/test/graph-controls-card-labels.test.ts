// @vitest-environment jsdom
import { describe, expect, test } from "vitest";
import { cardLabels } from "../src/renderers/doenet/graph-controls/labelWithLatex";

describe("a graph-controls card's labels", () => {
    test("a plain label names it and heads it", () => {
        const { labelForAria, labelForDisplay } = cardLabels(
            { label: " A ", labelHasLatex: false },
            "Point 1",
        );
        expect(labelForAria).toBe("A");
        expect(labelForDisplay).not.toBe("Point 1");
    });
    test("with no label, the fallback names it and heads it", () => {
        expect(
            cardLabels({ label: "  ", labelHasLatex: false }, "Point 1"),
        ).toEqual({ labelForAria: "Point 1", labelForDisplay: "Point 1" });
    });
    test("a LaTeX label is read as the fallback, and typeset as its heading", () => {
        const { labelForAria, labelForDisplay } = cardLabels(
            { label: "\\(x^2\\)", labelHasLatex: true },
            "Point 1",
        );
        expect(labelForAria).toBe("Point 1");
        expect(labelForDisplay).not.toBe("Point 1");
    });
});
