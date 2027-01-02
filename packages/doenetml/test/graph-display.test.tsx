// @vitest-environment jsdom
/**
 * How a graph is laid out and what it shows (#3345), as `DoenetViewer`
 * draws it: its width, ratio, border and placement; which axes, ticks and
 * tick labels it draws; its grid; and whether it has navigation buttons
 * and can be panned or zoomed.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { Provider } from "react-redux";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import type * as JSG from "jsxgraph";
import JXG from "jsxgraph";
import { Graph } from "../src/renderers/doenet/graph";
import { coreActions } from "../src/state/redux-slices/core";
import {
    axisAttributes,
    displayOf,
    tickHeights,
} from "../src/renderers/doenet/jsxgraph/axes";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
// jsdom has none; JSXGraph listens for printing through it.
window.matchMedia ??= (() => ({
    matches: false,
    addEventListener() {},
    removeEventListener() {},
    addListener() {},
    removeListener() {},
})) as unknown as typeof window.matchMedia;

let host: HTMLDivElement;
let root: Root;
beforeEach(() => {
    host = document.createElement("div");
    host.className = "doenet-document";
    document.body.appendChild(host);
    root = createRoot(host);
});
afterEach(() => {
    act(() => root.unmount());
    host.remove();
});

const store = {
    getState: () => ({ global: { renderingOnServer: false } }),
    subscribe: () => () => {},
    dispatch: () => Promise.resolve(),
} as any;

const BOUNDS = { xMin: -10, xMax: 10, yMin: -10, yMax: 10 };

let redraw: (p: Record<string, unknown>) => void = () => {};

/** Draw a graph with `props` and return the board it made; `redraw`
 * draws it again with other props. */
function drawGraph(props: Record<string, unknown>): JSG.Board {
    const before = new Set(Object.keys((JXG as any).boards));
    const draw = (p: Record<string, unknown>) =>
        act(() =>
            root.render(
                <Provider store={store}>
                    <Graph
                        node={
                            {
                                type: "element",
                                name: "graph",
                                attributes: {},
                                children: [],
                                data: { id: 3, props: { ...BOUNDS, ...p } },
                            } as any
                        }
                        ancestors=""
                        htmlId="g"
                    />
                </Provider>,
            ),
        );
    draw(props);
    redraw = draw;
    const id = Object.keys((JXG as any).boards).find((k) => !before.has(k))!;
    return (JXG as any).boards[id] as JSG.Board;
}

function axes(board: JSG.Board) {
    return board.objectsList.filter(
        (o: any) => o.elType === "axis",
    ) as unknown as JSG.Axis[];
}

function grids(board: JSG.Board) {
    return board.objectsList.filter((o: any) => o.elType === "grid");
}

describe("a graph's layout", () => {
    test("is named by its short description, as DoenetViewer's is", () => {
        drawGraph({ shortDescription: "An empty graph" });
        const description = host.querySelector<HTMLElement>("#g-description")!;
        expect(description.getAttribute("role")).toBe("img");
        expect(description.getAttribute("aria-label")).toBe("An empty graph");
        expect(description.getAttribute("aria-hidden")).toBe("false");
        // The board is in it, the objects' anchors after the board.
        expect(description.querySelector(":scope > .jxgbox#g")).not.toBeNull();
        // Without one, it is not an image (an unnamed one is an axe violation).
        redraw({ shortDescription: "" });
        expect(description.getAttribute("role")).toBeNull();
        expect(description.getAttribute("aria-label")).toBeNull();
    });
    test("is as wide and as tall as the core settled, with or without a border", () => {
        drawGraph({
            width: { size: 425, isAbsolute: true },
            aspectRatio: 2,
            showBorder: false,
        });
        const box = host.querySelector<HTMLElement>("#g")!;
        expect(box.style.width).toBe("425px");
        expect(box.style.aspectRatio.replace(/\s/g, "")).toMatch(/^2(\/1)?$/);
        expect(box.style.borderStyle).toBe("none");
        redraw({ width: { size: 300, isAbsolute: true }, showBorder: true });
        expect(box.style.width).toBe("300px");
        expect(box.style.border).toBe("2px solid var(--canvasText)");
    });

    test("is placed in the line or as a block aligned as it says", () => {
        drawGraph({ displayMode: "block", horizontalAlign: "right" });
        const placed = host.firstElementChild as HTMLElement;
        expect(placed.style.display).toBe("flex");
        expect(placed.style.justifyContent).toBe("right");
        redraw({ displayMode: "inline", horizontalAlign: "right" });
        expect(placed.style.display).toBe("inline-block");
        expect(placed.style.verticalAlign).toBe("middle");
    });
});

describe("a graph's axes", () => {
    test("are both drawn by default, with ticks and tick labels", () => {
        const board = drawGraph({});
        expect(axes(board)).toHaveLength(2);
        for (const axis of axes(board)) {
            const ticks = (axis as any).defaultTicks.visProp;
            expect(ticks.drawlabels).toBe(true);
            expect(ticks.majorheight).toBe(12);
        }
    });

    test("leave nothing on the board when they are made anew", () => {
        const board = drawGraph({ grid: "none" });
        const count = board.objectsList.length;
        for (const grid of ["dense", "none", "medium", "none"]) {
            redraw({ grid });
            expect(axes(board)).toHaveLength(2);
        }
        expect(board.objectsList).toHaveLength(count);
    });

    test("are drawn as each is shown, made and removed as that changes", () => {
        const board = drawGraph({ displayXAxis: false });
        expect(axes(board)).toHaveLength(1);
        // The y-axis alone labels zero.
        expect((axes(board)[0] as any).defaultTicks.visProp.drawzero).toBe(
            true,
        );
        redraw({ displayXAxis: true, displayYAxis: false });
        expect(axes(board)).toHaveLength(1);
        expect(axes(board)[0].point2.coords.usrCoords.slice(1)).toEqual([1, 0]);
        redraw({});
        expect(axes(board)).toHaveLength(2);
    });

    test("draw their ticks and tick labels as they say", () => {
        const board = drawGraph({
            displayXAxisTicks: false,
            displayYAxisTickLabels: false,
        });
        const [x, y] = axes(board) as any[];
        expect(x.defaultTicks.visProp.majorheight).toBe(0);
        expect(x.defaultTicks.visProp.minorheight).toBe(0);
        expect(x.defaultTicks.visProp.drawlabels).toBe(true);
        expect(y.defaultTicks.visProp.majorheight).toBe(12);
        expect(y.defaultTicks.visProp.drawlabels).toBe(false);
    });
    test("count their tick labels in a scale factor, as DoenetViewer's do", () => {
        // `xTickScaleFactor="pi"`, as the view sends it: a math tree.
        const board = drawGraph({
            xTickScaleFactor: "pi",
            yTickScaleFactor: null,
        });
        const [x, y] = axes(board) as any[];
        expect(x.defaultTicks.visProp.scale).toBeCloseTo(Math.PI);
        expect(x.defaultTicks.visProp.scalesymbol).toBe("π");
        expect(y.defaultTicks.visProp.scale).toBe(1);
        // Only a positive constant is a scale.
        const display = (f: unknown) =>
            axisAttributes("x", displayOf({ xTickScaleFactor: f })) as any;
        expect(display(["*", 2, "pi"]).ticks.scale).toBeCloseTo(2 * Math.PI);
        expect(display(["-", 3]).ticks.scale).toBeUndefined();
        expect(display("x").ticks.scale).toBeUndefined();
        expect(display(null).ticks.scale).toBeUndefined();
    });
});

describe("a graph's grid", () => {
    test("medium and dense draw lines at the major, then the minor ticks", () => {
        expect(tickHeights("medium", true)).toEqual({
            majorHeight: -1,
            minorHeight: 10,
        });
        expect(tickHeights("dense", true)).toEqual({
            majorHeight: -1,
            minorHeight: -1,
        });
        expect(tickHeights("none", false)).toEqual({
            majorHeight: 0,
            minorHeight: 0,
        });
        const board = drawGraph({ grid: "dense" });
        for (const axis of axes(board) as any[]) {
            expect(axis.defaultTicks.visProp.majorheight).toBe(-1);
            expect(axis.defaultTicks.visProp.minorheight).toBe(-1);
        }
        expect(grids(board)).toHaveLength(0);
    });

    test("of two spacings is a grid of its own, removed when it goes", () => {
        const board = drawGraph({ grid: [2, 5] });
        // JSXGraph draws it as its major lines and its minor ones.
        const [major] = grids(board) as any[];
        expect(major.visProp.majorstep).toEqual([2, 5]);
        redraw({ grid: [1, 1] });
        expect(grids(board)).toHaveLength(2);
        expect((grids(board)[0] as any).visProp.majorstep).toEqual([1, 1]);
        redraw({ grid: "none" });
        expect(grids(board)).toHaveLength(0);
    });

    test("of two frozen spacings, as the view sends them, draws", () => {
        // JSXGraph writes into its majorStep: a view's frozen array threw
        // and blanked the page.
        const board = drawGraph({ grid: Object.freeze([2, 3]) as any });
        expect(grids(board)).toHaveLength(2);
        expect((grids(board)[0] as any).visProp.majorstep).toEqual([2, 3]);
    });

    test("an axis's attributes follow the grid and its toggles", () => {
        const display = displayOf({ grid: "medium", displayYAxisTicks: false });
        const y = axisAttributes("y", display) as any;
        expect(y.ticks.majorHeight).toBe(-1);
        expect(y.ticks.minorHeight).toBe(0);
    });
});

describe("a graph's navigation", () => {
    /** Its buttons, as `DoenetViewer` draws them, or null when it has
     * none. */
    function navButtons() {
        const buttons = [
            ...host.querySelectorAll("#g_navigationbar .JXG_navigation_button"),
        ].map((b) => b.textContent);
        return buttons.length ? buttons : null;
    }

    test("is shown by default and can be turned off", () => {
        drawGraph({});
        expect(navButtons()).toEqual(["-", "o", "+"]);
        redraw({ showNavigation: false });
        expect(navButtons()).toBeNull();
    });

    test("fixAxes hides it and refuses a pan or a zoom", () => {
        const board = drawGraph({ fixAxes: true });
        expect(navButtons()).toBeNull();
        expect((board as any).attr.pan.enabled).toBe(false);
        expect((board as any).attr.zoom.wheel).toBe(false);
        redraw({ fixAxes: false });
        expect(navButtons()).not.toBeNull();
        expect((board as any).attr.pan.enabled).toBe(true);
        expect((board as any).attr.zoom.wheel).toBe(true);
    });
});

describe("a graph's bounds", () => {
    const changes = (sent: { mock: { calls: any[][] } }) =>
        sent.mock.calls.filter(
            ([action]) => action.actionName === "changeBoundingBox",
        );

    test("are sent when the reader changes them, not when the core does", () => {
        const sent = vi
            .spyOn(coreActions, "dispatchAction")
            .mockReturnValue({ type: "test/action" } as any);
        try {
            const board = drawGraph({});
            // jsdom lays nothing out: give the board's box a size.
            for (const side of ["clientWidth", "clientHeight"]) {
                Object.defineProperty(board.containerObj, side, { value: 400 });
            }
            board.setBoundingBox([-10, 10, 10, -10]);
            sent.mockClear();
            redraw({ xMin: 0.5, yMax: 5 });
            [0.5, 5, 10, -10].forEach((bound, i) =>
                expect(board.getBoundingBox()[i]).toBeCloseTo(bound, 9),
            );
            expect(changes(sent)).toEqual([]);
            act(() => {
                board.zoomIn();
            });
            expect(changes(sent)).toHaveLength(1);
        } finally {
            sent.mockRestore();
        }
    });
});

describe("a graph's controls panel (#3345)", () => {
    const point = (addControls: string) => ({
        controlType: "point",
        componentIdx: 12,
        pointNumber: 1,
        controlOrder: 0,
        x: 3,
        y: 4,
        addControls,
        label: "P",
        labelHasLatex: false,
        displayDigits: 3,
        displayDecimals: -1,
        displaySmallAsZero: 1e-14,
        padZeros: false,
        avoidScientificNotation: false,
    });
    const inputs = (type: string) =>
        host.querySelectorAll(`#g-controls input[type="${type}"]`).length;

    test("draws a point's sliders and inputs by the graph's mode, as DoenetViewer's", () => {
        drawGraph({
            addControls: "all",
            controlsPosition: "left",
            graphicalDescendantsForControls: [point("both")],
        });
        expect([inputs("range"), inputs("text")]).toEqual([2, 2]);
        expect(
            host.querySelector('[id^="g-controls_control_"][id$="-points"]'),
        ).not.toBeNull();
        // A graph with controls is a group.
        expect(host.querySelector("#g-description")!.getAttribute("role")).toBe(
            "group",
        );
        redraw({
            addControls: "slidersOnly",
            graphicalDescendantsForControls: [point("both")],
        });
        expect([inputs("range"), inputs("text")]).toEqual([2, 0]);
        redraw({
            addControls: "inputsOnly",
            graphicalDescendantsForControls: [point("both")],
        });
        expect([inputs("range"), inputs("text")]).toEqual([0, 1]);
    });

    test("coming or going leaves the graph drawn", () => {
        drawGraph({ addControls: "none", xLabel: "time", yLabel: "" });
        const drawn = () => {
            const box = host.querySelector(".jxgbox#g")!;
            return [
                // Its axes, and the label of one.
                box.querySelectorAll("svg line").length,
                box.textContent!.includes("time"),
            ];
        };
        expect(drawn()).toEqual([2, true]);
        for (const addControls of ["all", "none", "all"]) {
            redraw({
                addControls,
                graphicalDescendantsForControls: [point("both")],
                xLabel: "time",
                yLabel: "",
            });
            expect(host.querySelector("#g-controls") !== null).toBe(
                addControls === "all",
            );
            expect(drawn()).toEqual([2, true]);
        }
    });

    test("draws none without the mode or anything to control", () => {
        drawGraph({
            addControls: "none",
            graphicalDescendantsForControls: [point("both")],
        });
        expect(host.querySelector("#g-controls")).toBeNull();
        redraw({ addControls: "all", graphicalDescendantsForControls: [] });
        expect(host.querySelector("#g-controls")).toBeNull();
        // The board is still drawn.
        expect(host.querySelector(".jxgbox#g")).not.toBeNull();
    });
});
