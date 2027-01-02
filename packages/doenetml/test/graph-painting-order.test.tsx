// @vitest-environment jsdom
/**
 * What a graph draws in one layer is painted in the order written, also
 * where some of it appears later, is made anew or changes its layer
 * (graph.painting-order, #5750), and of two objects under the pointer the
 * one painted over the other is dragged. Through the real cells worker.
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
const store = createDoenetStore();
const host = document.createElement("div");
const root = createRoot(host);

const SOURCE = `<graph>
  <conditionalContent><case condition="$late"><circle name="c" filled radius="3" /></case></conditionalContent>
  <polygon name="p" filled vertices="$vertices" />
  <point name="A">(1,2)</point>
  <rectangle name="r" filled layer="$layer" />
  <text name="t" anchor="(1,1)" layer="$layer">a</text>
  <conditionalContent><case condition="$late"><point name="B">(1,2)</point></case></conditionalContent>
  <circle name="d" filled radius="2" />
  <text name="u" anchor="(1,1)">b</text>
</graph>
<boolean name="late">false</boolean>
<number name="layer">1</number>
<mathList name="vertices">(0,0) (1,0) (0,1)</mathList>
<updateValue name="show" type="boolean" target="$late" newValue="true" />
<updateValue name="more" target="$vertices" newValue="(0,0) (1,0) (1,1) (0,1)" />
<updateValue name="lower" type="number" target="$layer" newValue="0" />`;

let board: any;

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
    store.instance.worker = new CellsCoreWorker() as any;
    await store.dispatch(
        dastActions.setSourceAndStartWorker({
            source: SOURCE,
            flags: defaultFlags,
            attempt: {},
        }),
    );
    document.body.appendChild(host);
    const before = new Set(Object.keys((JXG as any).boards));
    await act(async () => {
        root.render(
            <Provider store={store}>
                <Element id={0} ancestors="" annotation="original" />
            </Provider>,
        );
    });
    await vi.waitFor(() => {
        const id = Object.keys((JXG as any).boards).find((k) => !before.has(k));
        board = (JXG as any).boards[id!];
        expect(
            board?.objectsList.filter((o: any) => o.elType === "circle").length,
        ).toBe(1);
    });
});
afterAll(async () => {
    await act(async () => root.unmount());
    host.remove();
});

/** The board's objects of a kind that are shown, by what sets them apart. */
const KINDS: Record<string, (o: any) => string | null> = {
    circle: (o) => `circle ${o.Radius()}`,
    polygon: (o) => `polygon ${o.vertices.length - 1}`,
};

/** The shapes filled on the board, as painted, each with its layer. */
function painted(): string[] {
    const names = new Map<unknown, string>();
    for (const o of board.objectsList) {
        const name = KINDS[o.elType]?.(o);
        if (name) names.set(o.rendNode, name);
    }
    return [...host.querySelectorAll("svg g > *")].flatMap(
        (node) => names.get(node) ?? [],
    );
}

async function press(name: string) {
    await act(async () => {
        host.querySelector<HTMLButtonElement>(`#${name}_button`)!.click();
    });
}

describe("what a graph draws in one layer", () => {
    it("is painted in the order written, however it came to be drawn", async () => {
        // The rectangle is on a layer over the others'.
        await vi.waitFor(() =>
            expect(painted()).toEqual(["polygon 3", "circle 2", "polygon 4"]),
        );

        // The first circle, which appears last, is under what follows it.
        await press("show");
        await vi.waitFor(() =>
            expect(painted()).toEqual([
                "circle 3",
                "polygon 3",
                "circle 2",
                "polygon 4",
            ]),
        );

        // A polygon of another number of vertices is made anew.
        await press("more");
        await vi.waitFor(() =>
            expect(painted()).toEqual([
                "circle 3",
                "polygon 4",
                "circle 2",
                "polygon 4",
            ]),
        );

        // The rectangle, on the others' layer now, is under the last circle.
        await press("lower");
        await vi.waitFor(() =>
            expect(painted()).toEqual([
                "circle 3",
                "polygon 4",
                "polygon 4",
                "circle 2",
            ]),
        );
    });

    it("is dragged as it is painted: the object over the others", () => {
        const times = board.objectsList
            .filter((o: any) => KINDS[o.elType])
            .map((o: any) => [KINDS[o.elType](o), o.lastDragTime.getTime()])
            .sort((a: any, b: any) => a[1] - b[1])
            .map(([name]: any) => name);
        expect(times).toEqual(painted());
    });
});
