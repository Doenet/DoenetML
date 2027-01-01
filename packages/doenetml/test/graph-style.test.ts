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
    boardLayer,
    dashOf,
    fillAttributes,
    labelColor,
    markerAttributes,
    strokeAttributes,
    type SelectedStyle,
} from "../src/renderers/doenet/jsxgraph/style";
import { sendClicked } from "../src/renderers/doenet/jsxgraph/use-graph-objects";
import {
    clampToBoard,
    placeCircleIndicator,
    placeOnBoard,
} from "../src/renderers/doenet/jsxgraph/off-graph";
import {
    endBoardDrag,
    startBoardDrag,
    trackBoardPointer,
} from "../src/renderers/doenet/jsxgraph/drag";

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
            // Filled, as DoenetViewer's: its color with no stroke.
            strokeColor: "none",
            fillColor: "#D4042D",
            fillOpacity: 0.7,
            strokeOpacity: 0.7,
            highlightFillColor: "var(--mainGray)",
            highlightStrokeColor: "var(--lightBlue)",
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
        // Open: its color's outline around an opaque background.
        expect(markerAttributes(STYLE, false, true)).toMatchObject({
            strokeColor: "#D4042D",
            fillOpacity: 1,
        });
        // A cross or a plus has no inside, so it is drawn open.
        expect(
            markerAttributes({ ...STYLE, markerStyle: "cross" }, false, false),
        ).toMatchObject({ face: "cross", fillColor: "var(--canvas)" });
        // An endpoint's own `open` decides over its style's.
        expect(
            markerAttributes({ ...STYLE, markerFilled: false }, false, false)
                .fillColor,
        ).toBe("#D4042D");
    });

    test("off the board, a marker points to the edge it went off", () => {
        expect(markerAttributes(STYLE, false, undefined, [0, 1]).face).toBe(
            "triangleup",
        );
        expect(markerAttributes(STYLE, false, undefined, [-1, 0]).face).toBe(
            "triangleleft",
        );
        // Off at a corner, the vertical edge decides.
        expect(markerAttributes(STYLE, false, undefined, [1, -1]).face).toBe(
            "triangledown",
        );
        // Its size is its own shape's, not the triangle's.
        expect(
            markerAttributes(
                { ...STYLE, markerStyle: "circle" },
                false,
                undefined,
                [1, 0],
            ),
        ).toMatchObject({ face: "triangleright", size: 5 });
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

    test("fills in a pattern when its fill style is one", () => {
        const circle = board.create("circle", [[0, 0], 1]);
        applyStyle(
            { fill: [circle], filled: true },
            {
                selectedStyle: {
                    ...STYLE,
                    fillStyle: "diagonal",
                    fillPatternOpacity: 0.8,
                },
            },
            false,
        );
        const fill = circle.getAttribute("fillColor") as string;
        expect(fill).toMatch(/^url\(#doenet-fill-pattern-/);
        // The pattern holds the fill's opacity; the shape is drawn opaque.
        expect(circle.getAttribute("fillOpacity")).toBe(1);
        const pattern = document.getElementById(fill.slice(5, -1))!;
        expect(pattern.tagName).toBe("pattern");
        expect(
            pattern.querySelector("rect")!.getAttribute("fill-opacity"),
        ).toBe("0.3");
        expect(
            pattern.querySelector("path")!.getAttribute("stroke-opacity"),
        ).toBe("0.8");
        // Not filled, no pattern.
        const ring = board.create("circle", [[0, 0], 2]);
        applyStyle(
            { fill: [ring], filled: false },
            { selectedStyle: { ...STYLE, fillStyle: "diagonal" } },
            false,
        );
        expect(ring.getAttribute("fillColor")).toBe("#1f5dff");
    });

    test("shows a point's and a shape's handles' coordinates while dragged unless showCoordsWhenDragging is false", () => {
        const info = (o: JSG.GeometryElement) => o.getAttribute("showInfobox");
        // As look.vertex() makes a shape's handle: no coordinates.
        const handle = () =>
            board.create("point", [1, 1], { showInfobox: false } as any);
        const point = board.create("point", [0, 0]);
        const vertex = handle();
        const part = handle();
        applyStyle(
            { marker: point, drag: [point], handles: [vertex], parts: [part] },
            {},
            false,
        );
        expect([info(point), info(vertex), info(part)]).toEqual([
            true,
            true,
            true,
        ]);
        // Written false: none.
        applyStyle(
            { marker: point, drag: [point], handles: [vertex], parts: [part] },
            { showCoordsWhenDragging: false },
            false,
        );
        expect([info(point), info(vertex), info(part)]).toEqual([
            false,
            false,
            false,
        ]);
        // Held in place, or drawn at the edge for being off the board: none.
        const held = board.create("point", [0, 0]);
        applyStyle({ marker: held, drag: [held] }, { fixed: true }, false);
        expect(info(held)).toBe(false);
        const off = board.create("point", [0, 0]);
        applyStyle({ marker: off, offSides: [1, 0] }, {}, false);
        expect(info(off)).toBe(false);
    });

    test("draws an object on a layer JSXGraph has, whatever layer the author writes", () => {
        // `layer="-1"` threw in JSXGraph's setLayer (the crash audit).
        for (const layer of [-1, NaN, 1e308, 0.5]) {
            const circle = board.create("circle", [[0, 0], 1], { layer: 3 });
            applyStyle({ stroke: [circle] }, { layer }, false);
            const drawn = circle.getAttribute("layer") as number;
            // Above its last, JSXGraph draws on its last.
            expect(drawn >= 0, `layer ${layer}`).toBe(true);
        }
        expect(boardLayer(-7)).toBe(0);
        expect(boardLayer(NaN)).toBe(0);
        expect(boardLayer(33)).toBe(33);
    });

    test("places a point off the board at its edge, and keeps a drag inside", () => {
        board.setBoundingBox([-10, 10, 10, -10]);
        expect(placeOnBoard(3, 4, board)).toEqual({
            x: 3,
            y: 4,
            sides: [0, 0],
        });
        // 1% inside the edge, as DoenetViewer's.
        expect(placeOnBoard(30, -40, board)).toEqual({
            x: 9.8,
            y: -9.8,
            sides: [1, -1],
        });
        expect(placeOnBoard(NaN, 4, board).sides).toEqual([0, 0]);
        expect(clampToBoard(-50, 2, board)).toEqual([-9.8, 2]);
    });

    test("marks a circle wholly off the board at the edge or corner nearest it", () => {
        board.setBoundingBox([-10, 10, 10, -10]);
        // Partly on the board: no marker.
        expect(placeCircleIndicator([12, 0], 3, board)).toBeNull();
        // Off the right edge: at the edge, level with its nearest point.
        expect(placeCircleIndicator([20, 2], 3, board)).toEqual({
            x: 9.8,
            y: 2,
            sides: [1, 0],
        });
        // Off past the upper right corner: at the corner.
        expect(placeCircleIndicator([20, 20], 3, board)).toEqual({
            x: 9.8,
            y: 9.8,
            sides: [1, 1],
        });
        // Its bounding square reaches the corner but its arc does not.
        expect(placeCircleIndicator([12, 12], 3, board)).toEqual({
            x: 9.8,
            y: 9.8,
            sides: [1, 1],
        });
        // Its arc reaches over the corner.
        expect(placeCircleIndicator([11, 11], 3, board)).toBeNull();
    });

    test("an angle's arc takes its line color only", () => {
        const arc = board.create("circle", [[0, 0], 1], { strokeWidth: 2 });
        applyStyle({ strokeColorOnly: [arc] }, { selectedStyle: STYLE }, false);
        expect(arc.getAttribute("strokeColor")).toBe("#1f5dff");
        expect(arc.getAttribute("strokeWidth")).toBe(2);
        expect(arc.getAttribute("dash")).toBe(0);
    });

    test("draws each object on its layer, above its kind's offset", () => {
        const side = board.create(
            "segment",
            [
                [0, 0],
                [1, 1],
            ],
            { layer: 2 },
        );
        const end = board.create("point", [1, 1], { layer: 3 });
        applyStyle({ stroke: [side], handles: [end] }, { layer: 2 }, false);
        expect(side.getAttribute("layer")).toBe(22);
        expect(end.getAttribute("layer")).toBe(23);
        applyStyle({ stroke: [side], handles: [end] }, { layer: 0 }, false);
        expect(side.getAttribute("layer")).toBe(2);
    });

    test("draws drag handles clear but for the handle color under the pointer", () => {
        const end = board.create("point", [1, 1]);
        applyStyle({ handles: [end] }, { selectedStyle: STYLE }, false);
        expect(end.getAttribute("fillColor")).toBe("none");
        expect(end.getAttribute("strokeColor")).toBe("none");
        expect(end.getAttribute("highlightFillColor")).toBe("#404040");
        applyStyle({ handles: [end] }, { selectedStyle: STYLE }, true);
        expect(end.getAttribute("highlightFillColor")).toBe("#b0b0b0");
    });

    test("a flipped axis gives the side as drawn", () => {
        board.setBoundingBox([10, 10, -10, -10]);
        expect(placeOnBoard(30, 0, board).sides).toEqual([-1, 0]);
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

        // Not movable, it is not lit under the pointer.
        expect(arrow.getAttribute("highlight")).toBe(false);

        applyStyle(targets, { fixLocation: true }, false);
        expect(head.getAttribute("fixed")).toBe(true);
        expect(tail.getAttribute("fixed")).toBe(true);
    });

    test("sends its click, not a drag, to the core (#3346)", () => {
        const line = board.create("line", [
            [0, 0],
            [1, 1],
        ]);
        const end = board.create("point", [0, 0]);
        const sent: any[] = [];
        // The line and its end, one element.
        sendClicked([line, end], (a) => sent.push(a), "lineClicked");
        const pointer = (clientX: number) => ({ clientX, clientY: 0 });
        const fire = (o: any, event: string, e: unknown) =>
            o.triggerEventHandlers([event], [e]);
        // A press at 0 let go at `to`, as JSXGraph tells the board of it and
        // every object under it.
        const press = (to: number) => {
            startBoardDrag(pointer(0));
            trackBoardPointer(pointer(to));
            endBoardDrag();
            const up = pointer(to);
            fire(line, "up", up);
            fire(end, "up", up);
        };
        // One request to the core: `lineClicked`, a pixel's slip allowed.
        press(1);
        expect(sent).toEqual(["lineClicked"]);
        // Moved, it is no click, though JSXGraph tells the end alone of the
        // drag, and not the line it is on.
        press(9);
        expect(sent).toHaveLength(1);
    });
});
