// @vitest-environment jsdom
/**
 * Graph objects' labels and the axes' labels (#3344), as `DoenetViewer`
 * draws them: the object's `labelForGraph`, typeset when it holds LaTeX,
 * where its `labelPosition` puts it, in the text's color or the object's;
 * none when it has none, and gone when it loses it.
 */
import { afterEach, beforeEach, describe, expect, test } from "vitest";
import JXG from "jsxgraph";
import type * as JSG from "jsxgraph";
import {
    axisLabelAttributes,
    labelAttributes,
    labelPlacement,
    standTextsOnTheirBottom,
    syncAxisLabel,
    syncLabel,
    type DrawnLabel,
} from "../src/renderers/doenet/jsxgraph/label";

// jsdom has none; JSXGraph listens for printing through it.
window.matchMedia ??= (() => ({
    matches: false,
    addEventListener() {},
    removeEventListener() {},
    addListener() {},
    removeListener() {},
})) as unknown as typeof window.matchMedia;

let div: HTMLDivElement;
let board: JSG.Board;
beforeEach(() => {
    div = document.createElement("div");
    div.id = "board-" + Math.random().toString(36).slice(2);
    div.style.width = "400px";
    div.style.height = "400px";
    document.body.appendChild(div);
    board = JXG.JSXGraph.initBoard(div.id, {
        boundingBox: [-5, 5, 5, -5],
        axis: false,
        showNavigation: false,
        showCopyright: false,
    });
});
afterEach(() => {
    JXG.JSXGraph.freeBoard(board);
    div.remove();
});

/** The text JSXGraph holds for an element's label (`plaintext`, or the
 * HTML it draws, which its types do not declare), or null when it shows
 * none. */
const labelText = (e: JSG.GeometryElement) => {
    if (!e.hasLabel || e.label!.visProp.visible === false) return null;
    const label = e.label as unknown as {
        plaintext?: string;
        htmlStr?: string;
    };
    return String(label.plaintext ?? label.htmlStr);
};

describe("a graph object's label", () => {
    test("is drawn, changed and removed with its props", () => {
        const point = board.create("point", [1, 1], {
            name: "",
            withLabel: false,
        });
        const drawn: DrawnLabel = { key: null };
        syncLabel(point, drawn, "point", {}, "purple");
        expect(point.hasLabel).toBeFalsy();

        syncLabel(point, drawn, "point", { labelForGraph: "P" }, "purple");
        expect(labelText(point)).toBe("P");

        syncLabel(
            point,
            drawn,
            "point",
            { labelForGraph: "Q", labelPosition: "lowerLeft" },
            "purple",
        );
        expect(labelText(point)).toBe("Q");
        expect(point.label!.visProp.anchorx).toBe("right");
        expect(point.label!.visProp.anchory).toBe("top");

        syncLabel(point, drawn, "point", { labelForGraph: "" }, "purple");
        expect(point.hasLabel).toBe(false);
    });

    test("is typeset when it holds LaTeX, and colored as its object when it applies its style", () => {
        const attributes = labelAttributes(
            "line",
            {
                labelForGraph: "\\(\\ell\\)",
                labelHasLatex: true,
                labelPosition: "top",
                applyStyleToLabel: true,
            },
            "green",
        );
        expect(attributes).toMatchObject({
            position: "top",
            anchorX: "middle",
            anchorY: "bottom",
            useMathJax: true,
            strokeColor: "green",
        });
        expect(
            labelAttributes("line", { labelForGraph: "m" }, "green"),
        ).toMatchObject({
            useMathJax: false,
            strokeColor: "var(--canvasText)",
        });
    });

    test("sits where its kind puts it", () => {
        expect(labelPlacement("point", undefined)).toMatchObject({
            offset: [5, 5],
            anchorX: "left",
            anchorY: "bottom",
        });
        expect(labelPlacement("point", "left")).toMatchObject({
            offset: [-10, 0],
            anchorX: "right",
        });
        expect(labelPlacement("line", "center")).toMatchObject({
            position: "top",
            anchorY: "middle",
        });
        expect(labelPlacement("line", "lowerright")).toMatchObject({
            position: "lrt",
        });
        // A curve's, as DoenetViewer's curve renderer: at its upper right
        // by default, anchored at its right.
        expect(labelPlacement("curve", undefined)).toMatchObject({
            position: "urt",
            offset: [-5, -10],
            anchorX: "right",
        });
        expect(labelPlacement("curve", "lowerLeft")).toMatchObject({
            position: "llft",
            offset: [5, 10],
            anchorX: "left",
        });
        expect(labelPlacement("shape", "anything").position).toBeUndefined();
    });

    test("a circle's or region's sits at JSXGraph's label offset, a polygon's at none", () => {
        // DoenetViewer leaves JSXGraph's offsets: [10, 10] for a circle and
        // a curve, 0 for a polygon and an angle.
        expect(labelPlacement("outline", undefined)).toEqual({
            offset: [10, 10],
            anchorX: "left",
            anchorY: "middle",
        });
        expect(labelPlacement("shape", undefined).offset).toEqual([0, 0]);
    });
});

describe("an axis's label", () => {
    test("is drawn at the axis's end, and moved or removed with its props", () => {
        const xaxis = board.create("axis", [
            [0, 0],
            [1, 0],
        ]);
        const drawn: DrawnLabel = { key: null };
        syncAxisLabel(xaxis, drawn, "x", { text: "time", hasLatex: false });
        expect(labelText(xaxis)).toBe("time");
        expect(xaxis.label!.visProp.position).toBe("rt");

        syncAxisLabel(xaxis, drawn, "x", {
            text: "t",
            hasLatex: false,
            position: "left",
        });
        expect(labelText(xaxis)).toBe("t");
        expect(xaxis.label!.visProp.position).toBe("lft");

        syncAxisLabel(xaxis, drawn, "x", { text: "", hasLatex: false });
        expect(xaxis.hasLabel).toBe(false);
    });

    test("with math is drawn in HTML, where MathJax's typeset takes room, and made anew when it changes", () => {
        const xaxis = board.create("axis", [
            [0, 0],
            [1, 0],
        ]);
        const drawn: DrawnLabel = { key: null };
        syncAxisLabel(xaxis, drawn, "x", { text: "\\(t\\)", hasLatex: true });
        const typeset = xaxis.label as unknown as {
            visProp: Record<string, unknown>;
        };
        expect(typeset.visProp.display).toBe("html");
        expect(typeset.visProp.usemathjax).toBe(true);

        // Plain text again: drawn in SVG, as the board's other texts.
        syncAxisLabel(xaxis, drawn, "x", { text: "time", hasLatex: false });
        const plain = xaxis.label as unknown as {
            visProp: Record<string, unknown>;
        };
        expect(plain).not.toBe(typeset);
        expect(plain.visProp.display).toBe("internal");
        expect(labelText(xaxis)).toBe("time");
    });

    test("of the y-axis sits by its position and alignment", () => {
        expect(
            axisLabelAttributes("y", { text: "h", hasLatex: true }),
        ).toMatchObject({
            position: "rt",
            offset: [-10, -5],
            anchorX: "right",
            useMathJax: true,
        });
        expect(
            axisLabelAttributes("y", {
                text: "h",
                hasLatex: false,
                position: "bottom",
                alignment: "right",
            }),
        ).toMatchObject({ position: "lft", offset: [10, 5], anchorX: "left" });
    });
});

describe("where a label stands", () => {
    test("one anchored at its bottom stands on its line's bottom, as an HTML text does", () => {
        board.options.text.display = "internal";
        standTextsOnTheirBottom(board);
        const dy = (anchorY: "top" | "bottom" | "middle") =>
            board
                .create("text", [1, 1, "A"], { anchorY })
                .rendNode.getAttribute("dy");
        expect(dy("bottom")).toBe("-0.25em");
        expect(dy("middle")).toBe("0.6ex");
        expect(dy("top")).toBe("1.6ex");
    });

    test("a function's or a curve's is by its labelPosition, `upperRight` unless written", () => {
        expect(labelAttributes("curve", {}, "red")).toMatchObject({
            position: "urt",
            anchorX: "right",
        });
    });

    test("an angle's is turned away from its arc by JSXGraph", () => {
        const { anchorX, anchorY } = labelAttributes("angle", {}, "red");
        expect([anchorX, anchorY]).toEqual(["auto", "auto"]);
    });
});
