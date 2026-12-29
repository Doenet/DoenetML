// @vitest-environment jsdom
/**
 * The regions of a graph drawn from the cells core (#2922): a
 * `<regionBetweenCurves>` and a `<regionBetweenCurveXAxis>` are each one
 * shaded outline over their boundary values, between their curves (or
 * their curve and the x-axis), as `DoenetViewer` draws them. A
 * `<regionHalfPlane>` draws nothing (regionHalfPlane.draws-nothing).
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { afterEach, beforeAll, describe, expect, test } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import JXG from "jsxgraph";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element, loadGraphRenderers } from "../src/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
// jsdom has none; JSXGraph listens for printing through it.
window.matchMedia ??= (() => ({
    matches: false,
    addEventListener() {},
    removeEventListener() {},
    addListener() {},
    removeListener() {},
})) as unknown as typeof window.matchMedia;
(globalThis as any).IntersectionObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
};
(globalThis as any).ResizeObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
};

const packages = resolve(__dirname, "../..");

beforeAll(async () => {
    await loadGraphRenderers();
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

let unmount: (() => void) | undefined;
afterEach(() => {
    unmount?.();
    unmount = undefined;
});

/** Draws a graph of `body`, and gives the shaded curves its board holds. */
async function shadedCurves(body: string) {
    const store = createDoenetStore();
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(`<graph>${body}</graph>`)),
    );
    store.dispatch(_dastReducerActions._setFlatDastRoot(bridge.flatDast()));
    const host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    unmount = () => {
        act(() => root.unmount());
        host.remove();
    };
    const before = new Set(Object.keys((JXG as any).boards));
    act(() =>
        root.render(
            <Provider store={store}>
                <Element
                    id={bridge.flatDast().children[0].id}
                    ancestors=""
                    annotation="original"
                />
            </Provider>,
        ),
    );
    const id = Object.keys((JXG as any).boards).find((k) => !before.has(k));
    const board = (JXG as any).boards[id!];
    expect(board).toBeTruthy();
    return board.objectsList.filter(
        (o: any) =>
            o.elType === "curve" &&
            o.getAttribute("visible") &&
            o.getAttribute("fillColor") !== "none" &&
            o.getAttribute("fillOpacity") > 0 &&
            o.dataX.length > 2,
    ) as { dataX: number[]; dataY: number[] }[];
}

const FUNCTIONS = `<function name="f">x^2/4</function><function name="h">x</function>`;

describe("a graph's regions", () => {
    test("a region between curves is shaded between them over its boundary values", async () => {
        const shaded = await shadedCurves(
            `${FUNCTIONS}<regionBetweenCurves boundaryValues="0 1">$f $h</regionBetweenCurves>`,
        );
        expect(shaded).toHaveLength(1);
        const { dataX, dataY } = shaded[0];
        for (let i = 0; i < dataX.length; i++) {
            const x = dataX[i];
            expect(x).toBeGreaterThanOrEqual(-1e-9);
            expect(x).toBeLessThanOrEqual(1 + 1e-9);
            // Between x²/4 and x, which meet at 0 and are apart at 1.
            expect(dataY[i]).toBeGreaterThanOrEqual(x ** 2 / 4 - 1e-6);
            expect(dataY[i]).toBeLessThanOrEqual(x + 1e-6);
        }
        expect(Math.max(...dataY)).toBeCloseTo(1, 6);
    });

    test("a region between a curve and the x-axis is shaded down to the axis", async () => {
        const shaded = await shadedCurves(
            `${FUNCTIONS}<regionBetweenCurveXAxis function="$f" boundaryValues="-1 1" />`,
        );
        expect(shaded).toHaveLength(1);
        const { dataX, dataY } = shaded[0];
        expect(Math.min(...dataX)).toBeCloseTo(-1, 6);
        expect(Math.max(...dataX)).toBeCloseTo(1, 6);
        expect(Math.min(...dataY)).toBeCloseTo(0, 6);
        expect(Math.max(...dataY)).toBeCloseTo(0.25, 6);
    });

    test("a half plane draws nothing", async () => {
        const shaded = await shadedCurves(
            `<regionHalfPlane boundaryValue="2"/><point>(1,1)</point>`,
        );
        expect(shaded).toEqual([]);
    });
});
