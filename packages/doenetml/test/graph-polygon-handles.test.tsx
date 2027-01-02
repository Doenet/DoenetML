// @vitest-environment jsdom
/**
 * A polygon draws a handle on each vertex the core lets move on its own
 * (`vertexIndicesDraggable`), and on no other, as `DoenetViewer`'s does
 * (#2981): a rigid polygon and a regular polygon are turned by vertex 0
 * alone, whose handle is the one the docs tell a reader to drag. Through
 * the real cells worker.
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
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { dastActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { defaultFlags } from "../src/DoenetML";
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const packages = resolve(__dirname, "../..");
const roots: ReturnType<typeof createRoot>[] = [];

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});
afterAll(async () => {
    for (const root of roots) {
        await act(async () => root.unmount());
    }
});

/** Draw `shape` alone in a graph: its JSXGraph polygon. */
async function draw(shape: string): Promise<any> {
    const store = createDoenetStore();
    store.instance.worker = new CellsCoreWorker() as any;
    await store.dispatch(
        dastActions.setSourceAndStartWorker({
            source: `<graph>${shape}</graph>`,
            flags: defaultFlags,
            attempt: {},
        }),
    );
    const host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    roots.push(root);
    const before = new Set(Object.keys((JXG as any).boards));
    await act(async () => {
        root.render(
            <Provider store={store}>
                <Element id={0} ancestors="" annotation="original" />
            </Provider>,
        );
    });
    let polygon: any;
    await vi.waitFor(() => {
        const id = Object.keys((JXG as any).boards).find((k) => !before.has(k));
        polygon = (JXG as any).boards[id!]?.objectsList.find(
            (o: any) => o.elType === "polygon",
        );
        expect(polygon).toBeTruthy();
    });
    return polygon;
}

/** Its vertices, the closing one left out. */
const verticesOf = (polygon: any): any[] =>
    polygon.vertices.slice(0, polygon.vertices.length - 1);

/** The visibility of the handles of `shape`'s vertices, in order. */
const handles = async (shape: string): Promise<boolean[]> =>
    verticesOf(await draw(shape)).map((v) => v.visProp.visible !== false);

describe("a polygon's vertex handles", () => {
    it("are on every vertex of a polygon whose vertices move", async () => {
        expect(
            await handles(`<polygon vertices="(-6,2) (-3,-2) (3,5) (-1,4)" />`),
        ).toEqual([true, true, true, true]);
    });

    it("are on vertex 0 alone of a rigid polygon", async () => {
        expect(
            await handles(
                `<polygon vertices="(-6,2) (-3,-2) (3,5) (-1,4)" rigid />`,
            ),
        ).toEqual([true, false, false, false]);
    });

    it("are on vertex 0 alone of a regular polygon", async () => {
        expect(
            await handles(`<regularPolygon numVertices="5" center="(0,0)" />`),
        ).toEqual([true, false, false, false, false]);
    });

    it("are on none when its vertices are not draggable", async () => {
        expect(
            await handles(
                `<polygon vertices="(-6,2) (-3,-2) (3,5)" verticesDraggable="false" />`,
            ),
        ).toEqual([false, false, false]);
    });

    it.each([
        ["over", "out"],
        ["hit", "keyfocusout"],
    ])("show on %s the shape, until %s", async (on, off) => {
        const polygon = await draw(
            `<polygon vertices="(-6,2) (-3,-2) (3,5)" />`,
        );
        const fills = () =>
            verticesOf(polygon).map((v) => v.visProp.fillcolor !== "none");
        expect(fills()).toEqual([false, false, false]);
        act(() => polygon.triggerEventHandlers([on], [new Event(on)]));
        expect(fills()).toEqual([true, true, true]);
        act(() => polygon.triggerEventHandlers([off], [new Event(off)]));
        expect(fills()).toEqual([false, false, false]);
    });
});
