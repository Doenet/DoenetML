// @vitest-environment jsdom
/**
 * JSXGraph writes into the arrays and objects it is given, and the view
 * the store holds is frozen: a renderer that hands one straight to it
 * throws and blanks the page. Every object a graph draws, from the cells
 * core's own view deep-frozen, is drawn and drawn again.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { afterEach, beforeAll, describe, expect, test, vi } from "vitest";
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
    // The graph renderers load when a graph is first drawn; this test
    // draws at once, so it loads them first.
    await loadGraphRenderers();
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

function deepFreeze<T>(value: T): T {
    if (value && typeof value === "object" && !Object.isFrozen(value)) {
        Object.freeze(value);
        for (const v of Object.values(value)) deepFreeze(v);
    }
    return value;
}

const SOURCE = `<graph name="g" grid="2 3">
<point name="P" styleNumber="2"><label>P</label>(1,2)</point>
<point>(100,2)</point>
<line through="(0,0) (1,1)" lineStyle="dashed"><label>l</label></line>
<lineSegment endpoints="(1,1) (2,3)" />
<ray through="(0,1) (2,2)" />
<vector tail="(1,0)" head="(2,1)" />
<circle center="(1,1)" radius="2" filled fillStyle="hatch" />
<circle center="(100,100)" radius="1" />
<polygon vertices="(0,0) (1,0) (0,1)" filled />
<polyline vertices="(0,0) (2,1) (3,3)" />
<triangle />
<rectangle />
<regularPolygon numVertices="5" />
<angle through="(1,0) (0,0) (0,1)" />
<curve through="(-3,1) (0,4) (3,1)" bezierControlsAlwaysVisible />
<curve><function>x^2</function></curve>
<function name="f">x^2/4</function>
<function name="h">x</function>
<regionBetweenCurves boundaryValues="0 1">$f $h</regionBetweenCurves>
<regionBetweenCurveXAxis function="$f" boundaryValues="-1 1" />
<equilibriumCurve through="(0,0) (1,1)" />
<cobwebPolyline function="$f" numPoints="3" />
<slopeField>y - x</slopeField>
<vectorField>(-y, x)</vectorField>
<legend><label>f</label><label>h</label></legend>
</graph>`;

let unmount: (() => void) | undefined;
afterEach(() => {
    unmount?.();
    unmount = undefined;
});

describe("a graph drawn from the view frozen", () => {
    test("draws every object, and draws them again", async () => {
        const store = createDoenetStore();
        const bridge = await loadCellsDocument(
            normalizeDocumentDast(lezerToDast(SOURCE)),
        );
        const errors: unknown[] = [];
        const consoleError = vi
            .spyOn(console, "error")
            .mockImplementation((...args) => errors.push(args));
        const onError = (e: ErrorEvent) => errors.push(e.error ?? e.message);
        window.addEventListener("error", onError);

        const view = () => deepFreeze(bridge.flatDast());
        store.dispatch(_dastReducerActions._setFlatDastRoot(view()));
        const host = document.createElement("div");
        document.body.appendChild(host);
        const root = createRoot(host);
        unmount = () => {
            act(() => root.unmount());
            host.remove();
            window.removeEventListener("error", onError);
            consoleError.mockRestore();
        };
        const graphId = view().children[0].id;
        act(() =>
            root.render(
                <Provider store={store}>
                    <Element id={graphId} ancestors="" annotation="original" />
                </Provider>,
            ),
        );
        // Again, from a view of new frozen values, as an update sends.
        act(() => {
            store.dispatch(_dastReducerActions._setFlatDastRoot(view()));
        });

        const readOnly = errors.filter((e) =>
            /read.only|not extensible|frozen/i.test(String(e)),
        );
        expect(readOnly).toEqual([]);
        const board = Object.values((JXG as any).boards).at(-1) as any;
        expect(board).toBeTruthy();
        const types = new Set(
            board.objectsList.map((o: any) => o.elType as string),
        );
        for (const type of [
            "point",
            "line",
            "segment",
            "circle",
            "polygon",
            "angle",
            "arc",
            "curve",
            "grid",
        ]) {
            expect(types, type).toContain(type);
        }
    });
});
