// @vitest-environment jsdom
/**
 * The marks a slope field draws, from the cells core's own view: of a
 * function that is no formula, its pieces or the spline through its points,
 * as of one that is (#5467).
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

const packages = resolve(__dirname, "../..");

beforeAll(async () => {
    // The graph renderers load when a graph is first drawn; this test
    // draws at once, so it loads them first.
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

/** The slope of the mark drawn at each `x` with one: those at `y` of 0 of a
 * slope field of `$f`, `f` defined by `source`. */
async function slopes(source: string): Promise<Record<number, number>> {
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(
            lezerToDast(
                `<graph><slopeField>$f</slopeField></graph><setup>${source}</setup>`,
            ),
        ),
    );
    const store = createDoenetStore();
    const view = bridge.flatDast();
    store.dispatch(_dastReducerActions._setFlatDastRoot(view));
    const host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    unmount = () => {
        act(() => root.unmount());
        host.remove();
    };
    act(() =>
        root.render(
            <Provider store={store}>
                <Element
                    id={view.children[0].id}
                    ancestors=""
                    annotation="original"
                />
            </Provider>,
        ),
    );
    const board = Object.values((JXG as any).boards).at(-1) as any;
    // jsdom lays nothing out, so the board has no size until it is given one.
    act(() => {
        board.resizeContainer(400, 400);
        board.setBoundingBox([-10, 10, 10, -10]);
    });
    const [curve] = board.objectsList.filter((o: any) => o.elType === "curve");
    const out: Record<number, number> = {};
    for (let i = 0; i + 1 < curve.dataX.length; i += 3) {
        const [x0, x1] = curve.dataX.slice(i, i + 2);
        const [y0, y1] = curve.dataY.slice(i, i + 2);
        if (Math.abs(y0 + y1) < 1e-9) {
            out[Math.round((x0 + x1) * 5) / 10] = (y1 - y0) / (x1 - x0);
        }
    }
    return out;
}

describe("a slope field", () => {
    test("of a formula draws its slopes", async () => {
        const drawn = await slopes(`<function name="f">x/2</function>`);
        expect(drawn[-4]).toBeCloseTo(-2);
        expect(drawn[4]).toBeCloseTo(2);
    });

    test("of a piecewise function draws each piece's, and none where no piece is", async () => {
        const drawn = await slopes(
            `<piecewiseFunction name="f"><function domain="(-infinity,0)">-1</function><function domain="[2,infinity)">x/2</function></piecewiseFunction>`,
        );
        expect(drawn[-4]).toBeCloseTo(-1);
        expect(drawn[0]).toBeUndefined();
        expect(drawn[2]).toBeCloseTo(1);
        expect(drawn[4]).toBeCloseTo(2);
    });

    test("of a function through points draws its spline's", async () => {
        const drawn = await slopes(
            `<function name="f" through="(-4,1) (0,3) (4,1)"/>`,
        );
        expect(drawn[-4]).toBeCloseTo(1);
        expect(drawn[-2]).toBeCloseTo(2.5);
        expect(drawn[0]).toBeCloseTo(3);
        expect(drawn[4]).toBeCloseTo(1);
    });
});
