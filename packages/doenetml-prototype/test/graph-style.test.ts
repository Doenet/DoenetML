// @vitest-environment jsdom
/**
 * Graph objects drawn in their style (#2921) and held in place (#3292):
 * the stroke, fill and marker a core's `selectedStyle` gives them, in the
 * light theme or the dark one, the color of their label's text, and what a
 * drag may move when `fixed`, `fixLocation` or `movable` say.
 */
import { afterEach, beforeEach, describe, expect, test } from "vitest";
import JXG from "jsxgraph";
import type * as JSG from "jsxgraph";
import {
    applyStyle,
    dashOf,
    fillAttributes,
    labelColor,
    markerAttributes,
    strokeAttributes,
    type SelectedStyle,
} from "../src/renderers/doenet/jsxgraph/style";
import { sendClicked } from "../src/renderers/doenet/jsxgraph/use-graph-objects";

// jsdom has none; JSXGraph listens for printing through it.
window.matchMedia ??= (() => ({
    matches: false,
    addEventListener() {},
    removeEventListener() {},
    addListener() {},
    removeListener() {},
})) as unknown as typeof window.matchMedia;

const STYLE: SelectedStyle = {
    lineColor: "#1f5dff",
    lineColorDarkMode: "#648FFF",
    lineWidth: 4,
    lineStyle: "dotted",
    lineOpacity: 0.7,
    fillColor: "#1f5dff",
    fillColorDarkMode: "#648FFF",
    fillOpacity: 0.3,
    markerColor: "#D4042D",
    markerColorDarkMode: "#F1466A",
    markerStyle: "triangle",
    markerSize: 5,
    markerFilled: true,
    markerOpacity: 0.7,
};

describe("a style's attributes", () => {
    test("a stroke takes its color for the theme, width, dash and opacity", () => {
        expect(strokeAttributes(STYLE, false)).toMatchObject({
            strokeColor: "#1f5dff",
            strokeWidth: 4,
            dash: 1,
            strokeOpacity: 0.7,
            highlightStrokeOpacity: 0.35,
        });
        expect(strokeAttributes(STYLE, true).strokeColor).toBe("#648FFF");
        // An unstable equilibrium is dashed whatever its line style.
        expect(strokeAttributes(STYLE, false, { dashed: true }).dash).toBe(2);
        expect(strokeAttributes(undefined, false)).toEqual({});
    });

    test("dashes as styleToDash does", () => {
        expect(dashOf("dashed")).toBe(2);
        expect(dashOf("dotted")).toBe(1);
        expect(dashOf("solid")).toBe(0);
        expect(dashOf(undefined, true)).toBe(2);
    });

    test("a fill's opacity is its style's only when it is filled", () => {
        expect(fillAttributes(STYLE, false, true)).toMatchObject({
            fillColor: "#1f5dff",
            fillOpacity: 0.3,
        });
        expect(fillAttributes(STYLE, false, false)).not.toHaveProperty(
            "fillOpacity",
        );
    });

    test("a marker takes its shape, size and color; open is drawn hollow", () => {
        expect(markerAttributes(STYLE, false, undefined)).toMatchObject({
            face: "triangleup",
            // A triangle is drawn larger, as normalizePointSize does.
            size: 7.5,
            strokeColor: "#D4042D",
            fillColor: "#D4042D",
            fillOpacity: 0.7,
        });
        expect(markerAttributes(STYLE, true, undefined).fillColor).toBe(
            "#F1466A",
        );
        expect(markerAttributes(STYLE, false, true).fillColor).toBe(
            "var(--canvas)",
        );
        expect(
            markerAttributes(
                { ...STYLE, markerFilled: false },
                false,
                undefined,
            ).fillColor,
        ).toBe("var(--canvas)");
        // An endpoint's own `open` decides over its style's.
        expect(
            markerAttributes({ ...STYLE, markerFilled: false }, false, false)
                .fillColor,
        ).toBe("#D4042D");
    });

    test("a label is in its text's color, or the object's with applyStyleToLabel", () => {
        const labelTextStyle = {
            textColor: "#2963FF",
            textColorDarkMode: "#92B4FF",
        };
        expect(labelColor({ labelTextStyle }, "#1f5dff", false)).toBe(
            "#2963FF",
        );
        expect(labelColor({ labelTextStyle }, "#1f5dff", true)).toBe("#92B4FF");
        expect(
            labelColor(
                { labelTextStyle, applyStyleToLabel: true },
                "#1f5dff",
                false,
            ),
        ).toBe("#1f5dff");
        expect(labelColor({}, undefined, false)).toBe("var(--canvasText)");
    });
});

describe("a style drawn on a board", () => {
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

    test("strokes and fills its objects", () => {
        const circle = board.create("circle", [[0, 0], 1]);
        applyStyle(
            { stroke: [circle], fill: [circle], filled: true },
            { selectedStyle: STYLE },
            false,
        );
        expect(circle.getAttribute("strokeColor")).toBe("#1f5dff");
        expect(circle.getAttribute("strokeWidth")).toBe(4);
        expect(circle.getAttribute("dash")).toBe(1);
        expect(circle.getAttribute("fillOpacity")).toBe(0.3);
    });

    test("fixes what a drag moves while it is held, and its parts too", () => {
        const head = board.create("point", [1, 1]);
        const tail = board.create("point", [0, 0]);
        const arrow = board.create("segment", [tail, head]);
        const targets = { drag: [arrow], parts: [head, tail] };

        applyStyle(targets, { movable: true }, false);
        expect(arrow.getAttribute("fixed")).toBe(false);

        // Not movable whole (`draggable="false"`), its ends still are.
        applyStyle(targets, { movable: false }, false);
        expect(arrow.getAttribute("fixed")).toBe(true);
        expect(head.getAttribute("fixed")).toBe(false);

        applyStyle(targets, { fixLocation: true }, false);
        expect(head.getAttribute("fixed")).toBe(true);
        expect(tail.getAttribute("fixed")).toBe(true);
    });

    test("sends its click, not a drag, to the core (#3346)", () => {
        const line = board.create("line", [
            [0, 0],
            [1, 1],
        ]);
        const sent: any[] = [];
        sendClicked(line, (a) => sent.push(a), 7, "line", "lineClicked");
        const fire = (e: string) =>
            (line as any).triggerEventHandlers([e], [{}]);
        fire("down");
        fire("up");
        // One request to the core (a thunk that dispatches `lineClicked`).
        expect(sent).toHaveLength(1);
        fire("down");
        fire("drag");
        fire("up");
        expect(sent).toHaveLength(1);
    });
});
