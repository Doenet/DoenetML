// @vitest-environment jsdom
/**
 * During a drag a graph object is drawn only where the core puts it, as
 * `DoenetViewer` draws it, not under the pointer until the mouse is let go
 * (#5902); and a drag asks for as far as the pointer is from where it went
 * down, so a slow one on a grid still moves the object. Through the real
 * cells worker.
 */
vi.hoisted(() => {
    process.env.browser = "true";
});
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import JXG from "jsxgraph";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { dastActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { defaultFlags } from "../src/DoenetML";
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const packages = resolve(__dirname, "../..");
let unmount: (() => Promise<void>) | null = null;

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});
afterEach(async () => {
    await unmount?.();
    unmount = null;
});

/** Draw `shapes` in a graph; its board, once `elType` is on it. */
async function draw(shapes: string, elType: string): Promise<any> {
    const store = createDoenetStore();
    store.instance.worker = new CellsCoreWorker() as any;
    await store.dispatch(
        dastActions.setSourceAndStartWorker({
            source: `<graph>${shapes}</graph>`,
            flags: defaultFlags,
            attempt: {},
        }),
    );
    const host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    unmount = async () => {
        await act(async () => root.unmount());
        host.remove();
    };
    const before = new Set(Object.keys((JXG as any).boards));
    await act(async () => {
        root.render(
            <Provider store={store}>
                <Element id={0} ancestors="" annotation="original" />
            </Provider>,
        );
    });
    let board: any;
    await vi.waitFor(() => {
        const id = Object.keys((JXG as any).boards).find((k) => !before.has(k));
        board = (JXG as any).boards[id!];
        expect(find(board, elType)).toBeTruthy();
    });
    // jsdom lays nothing out: a size, so that a pixel is some distance.
    board.resizeContainer(400, 400);
    board.setBoundingBox([-10, 10, 10, -10]);
    return board;
}

function find(board: any, elType: string): any {
    return board?.objectsList.find(
        (o: any) => o.elType === elType && o.visProp.visible !== false,
    );
}

/**
 * Drag `object` as JSXGraph does: a press, and at each of `steps` (in the
 * graph's units, from the press) JSXGraph moves it under the pointer, then
 * tells of the drag. After each step `check` is called with where `points`
 * are drawn, before the pointer comes up.
 */
async function drag(
    board: any,
    object: any,
    points: any[],
    steps: [number, number][],
    check: (at: [number, number][], step: number) => void,
) {
    // Not an `Event`: jsdom rounds the coordinates of one.
    const pointer = (type: string, [x, y]: [number, number]) => ({
        type,
        clientX: 100 + x * board.unitX,
        clientY: 100 - y * board.unitY,
        pointerId: 1,
    });
    const isPlaced = points[0] === object;
    const start: [number, number] = [points[0].X(), points[0].Y()];
    let last: [number, number] = [0, 0];
    board.triggerEventHandlers(["down"], [pointer("pointerdown", [0, 0])]);
    object.triggerEventHandlers(["down"], [pointer("pointerdown", [0, 0])]);
    for (const [i, to] of steps.entries()) {
        await act(async () => {
            // A point goes under the pointer; anything else moves by the
            // last step.
            for (const p of points) {
                p.coords.setCoordinates(
                    (JXG as any).COORDS_BY_USER,
                    isPlaced
                        ? [start[0] + to[0], start[1] + to[1]]
                        : [p.X() + to[0] - last[0], p.Y() + to[1] - last[1]],
                );
            }
            last = to;
            object.triggerEventHandlers(["drag"], [pointer("pointermove", to)]);
        });
        await new Promise((r) => setTimeout(r, 60));
        await act(async () => {});
        check(
            points.map((p) => [p.X(), p.Y()]),
            i,
        );
    }
    await act(async () => {
        object.triggerEventHandlers(["up"], [pointer("pointerup", last)]);
        board.triggerEventHandlers(["up"], [pointer("pointerup", last)]);
    });
}

/** Steps of 0.2 to the right, as a slow drag takes them. */
const SLOW: [number, number][] = Array.from({ length: 12 }, (_, i) => [
    0.2 * (i + 1),
    0,
]);

describe("a graph object being dragged", () => {
    it("is drawn only on its grid, and a slow drag moves it there", async () => {
        const board = await draw(
            `<point>(2,5)<constrainToGrid dx="2" dy="5"/></point>`,
            "point",
        );
        const point = find(board, "point");
        await drag(board, point, [point], SLOW, ([[x, y]]) => {
            expect([2, 4]).toContain(x);
            expect(y).toBe(5);
        });
        expect(point.X()).toBe(4);
    });

    it("dragged whole, a segment is drawn where its ends may go", async () => {
        const board = await draw(
            `<point name="P" hide>(2,5)<constrainToGrid dx="2" dy="5"/></point>
             <lineSegment endpoints="$P ($P.x,1)"/>`,
            "segment",
        );
        const segment = find(board, "segment");
        const ends = [segment.point1, segment.point2];
        await drag(board, segment, ends, SLOW, ([[x1, y1], [x2, y2]]) => {
            expect([2, 4]).toContain(x1);
            expect(x2).toBe(x1);
            expect([y1, y2]).toEqual([5, 1]);
        });
        expect(segment.point1.X()).toBe(4);
    });

    it("moved by an arrow key, leaves its grid point after enough of them", async () => {
        const board = await draw(
            `<point>(2,5)<constrainToGrid dx="2" dy="5"/></point>`,
            "point",
        );
        const point = find(board, "point");
        const at: number[] = [];
        for (let i = 0; i < 6; i++) {
            await act(async () => {
                point.coords.setCoordinates((JXG as any).COORDS_BY_USER, [
                    point.X() + 0.25,
                    point.Y(),
                ]);
                point.triggerEventHandlers(
                    ["drag"],
                    [new KeyboardEvent("keydown", { key: "ArrowRight" })],
                );
            });
            await new Promise((r) => setTimeout(r, 60));
            await act(async () => {});
            at.push(point.X());
        }
        expect(new Set(at)).toEqual(new Set([2, 4]));
        expect(at.at(-1)).toBe(4);
    });
});
