// @vitest-environment jsdom
/**
 * A curve through points drawn as `DoenetViewer`'s Bézier curve (#2922,
 * #3346): at rest only the curve shows; pressed, its points show; pressing
 * a point shows its controls; a press elsewhere hides them again.
 * `bezierControlsAlwaysVisible` shows them all, `hiddenControls` never a
 * point's, and a curve held in place has none. A click of a curve not
 * fixed sends `switchCurve`, where switchable, then `curveClicked`.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { Provider } from "react-redux";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import type * as JSG from "jsxgraph";
import JXG from "jsxgraph";
import { GraphContext } from "../src/renderers/doenet/graph";
import { PolylineInGraph } from "../src/renderers/doenet/graph-polyline";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
// jsdom has none; JSXGraph listens for printing through it.
window.matchMedia ??= (() => ({
    matches: false,
    addEventListener() {},
    removeEventListener() {},
    addListener() {},
    removeListener() {},
})) as unknown as typeof window.matchMedia;

// The thunk sending an action to the worker becomes a plain action the
// test store records.
vi.mock("../src/state/redux-slices/core", async (original) => {
    const actual = (await original()) as any;
    return {
        ...actual,
        coreActions: {
            ...actual.coreActions,
            dispatchAction: (action: unknown) => ({
                type: "test/dispatchAction",
                payload: action,
            }),
        },
    };
});

let sent: string[] = [];
const store = {
    getState: () => ({ global: { renderingOnServer: false } }),
    subscribe: () => () => {},
    dispatch: (a: any) => {
        if (a?.type === "test/dispatchAction") {
            sent.push(a.payload.actionName);
        }
        return Promise.resolve();
    },
} as any;

let host: HTMLDivElement;
let root: Root;
let board: JSG.Board;
beforeEach(() => {
    sent = [];
    host = document.createElement("div");
    document.body.appendChild(host);
    const div = document.createElement("div");
    div.id = "curve-board-" + Math.random().toString(36).slice(2);
    document.body.appendChild(div);
    board = JXG.JSXGraph.initBoard(div.id, {
        boundingBox: [-10, 10, 10, -10],
        axis: false,
        showNavigation: false,
        showCopyright: false,
    });
    root = createRoot(host);
});
afterEach(() => {
    act(() => root.unmount());
    JXG.JSXGraph.freeBoard(board);
    host.remove();
});

const THROUGH: [number, number][] = [
    [-4, 0],
    [0, 3],
    [4, 0],
];

function draw(extra: Record<string, unknown> = {}) {
    const node = {
        type: "element",
        name: "polyline",
        children: [],
        attributes: {},
        data: {
            id: 7,
            props: {
                numericalVertices: THROUGH,
                numericalThroughPoints: THROUGH,
                numericalControlPoints: THROUGH.map(([x, y]) => [
                    [x - 1, y],
                    [x + 1, y],
                ]),
                vectorControlDirections: ["both", "both", "both"],
                labelForGraph: "",
                ...extra,
            },
        },
    } as any;
    act(() =>
        root.render(
            <Provider store={store}>
                <GraphContext.Provider value={board}>
                    <PolylineInGraph node={node} ancestors="" />
                </GraphContext.Provider>
            </Provider>,
        ),
    );
}

const points = () =>
    board.objectsList.filter(
        (o: any) => o.elType === "point" && o.getAttribute("visible"),
    ) as JSG.Point[];
/** The points drawn in a color, not only under the pointer. */
const solid = () =>
    points().filter((p) => p.getAttribute("fillColor") !== "none");
const arms = () =>
    board.objectsList.filter(
        (o: any) => o.elType === "segment" && o.getAttribute("visible"),
    );
const fire = (o: JSG.GeometryElement | JSG.Board, e: string) =>
    act(() => (o as any).triggerEventHandlers([e], [{}]));

describe("a curve through points", () => {
    test("at rest shows only the curve, its points under the pointer", () => {
        draw();
        // Its three points are there to be pressed, but clear.
        expect(points()).toHaveLength(3);
        expect(solid()).toHaveLength(0);
        expect(arms()).toHaveLength(0);
    });

    test("pressed, shows its points; a point pressed, its controls; elsewhere, none", () => {
        draw();
        const curve = board.objectsList.find(
            (o: any) => o.elType === "curve",
        ) as JSG.GeometryElement;
        fire(curve, "down");
        fire(board, "up");
        expect(solid()).toHaveLength(3);
        expect(arms()).toHaveLength(0);

        // The middle point's two controls; an end's outer one does not
        // show, as the curve does not go on past it.
        const [, middle] = points();
        fire(middle, "down");
        fire(board, "up");
        expect(arms()).toHaveLength(2);
        const [first] = points();
        fire(first, "down");
        fire(board, "up");
        expect(arms()).toHaveLength(3);

        // A press elsewhere hides them.
        fire(board, "up");
        expect(solid()).toHaveLength(0);
        expect(arms()).toHaveLength(0);
    });

    test("bezierControlsAlwaysVisible shows them all, hiddenControls not a point's", () => {
        draw({
            bezierControlsAlwaysVisible: true,
            hiddenControls: [false, true, false],
        });
        expect(solid().length).toBeGreaterThanOrEqual(3);
        // The ends' inner controls; the middle's are hidden.
        expect(arms()).toHaveLength(2);
        fire(board, "up");
        expect(arms()).toHaveLength(2);
    });

    test("held in place, has no handles", () => {
        draw({ fixLocation: true, bezierControlsAlwaysVisible: true });
        expect(points()).toHaveLength(0);
        expect(arms()).toHaveLength(0);
    });

    test("a press sends curveFocused, and a click switchCurve where switchable, then curveClicked; fixed, nothing", () => {
        const curve = () =>
            board.objectsList.find(
                (o: any) => o.elType === "curve",
            ) as JSG.GeometryElement;
        const click = () => {
            fire(curve(), "down");
            fire(curve(), "up");
        };
        draw();
        click();
        expect(sent).toEqual(["curveFocused", "curveClicked"]);

        sent = [];
        draw({ switchable: true });
        click();
        expect(sent).toEqual(["curveFocused", "switchCurve", "curveClicked"]);

        sent = [];
        draw({ switchable: true, fixed: true });
        click();
        expect(sent).toEqual([]);
    });
});

describe("a function's curve", () => {
    test("a sample with no value is a gap, not a drop to 0", () => {
        // A function on an open interval: the core has no value at its ends.
        draw({
            numericalVertices: [
                [-2, null],
                [-1, 1],
                [0, 0],
                [1, 1],
                [2, null],
            ],
            numericalThroughPoints: undefined,
            numericalControlPoints: undefined,
            vectorControlDirections: undefined,
        });
        const curve = board.objectsList.find(
            (o: any) => o.elType === "curve",
        ) as any;
        expect(curve.dataX).toEqual([-2, -1, 0, 1, 2]);
        expect(curve.dataY[0]).toBeNaN();
        expect(curve.dataY[4]).toBeNaN();
        expect(curve.dataY.slice(1, 4)).toEqual([1, 0, 1]);
    });
});
