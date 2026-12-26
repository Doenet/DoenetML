// @vitest-environment jsdom
/**
 * Children of a graph that once had no graph renderer, and were dropped:
 * a graph inside a graph, which draws no board of its own but puts its
 * children on the outer graph's board, after an empty `<span>` with its
 * id, as `DoenetViewer`'s `graph.tsx` draws one (`haveGraphParent`); and
 * an `<me>`, drawn at its anchor as an `<md>` is.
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

/** Draw `source`, a document whose first child is a graph, and return
 * its host and the board it made. */
async function draw(source: string) {
    const store = createDoenetStore();
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(source)),
    );
    const view = bridge.flatDast();
    store.dispatch(_dastReducerActions._setFlatDastRoot(view));
    const host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    unmount = () => {
        act(() => root.unmount());
        host.remove();
    };
    const boardsBefore = Object.keys((JXG as any).boards).length;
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
    const boards = Object.values((JXG as any).boards);
    return {
        host,
        newBoards: boards.length - boardsBefore,
        board: boards.at(-1) as any,
    };
}

describe("a graph in a graph", () => {
    test("draws its children on the outer board", async () => {
        const { host, newBoards, board } = await draw(`<graph name="g">
<graph name="h"><point name="P">(1,2)</point></graph>
<point name="Q">(3,4)</point>
</graph>`);

        expect(newBoards).toBe(1);
        expect(host.querySelectorAll(".jxgbox")).toHaveLength(1);
        const inner = host.querySelector("#h");
        expect(inner?.tagName).toBe("SPAN");
        expect(inner?.childNodes).toHaveLength(0);
        const points = board.objectsList.filter(
            (o: any) => o.elType === "point" && o.visProp.visible !== false,
        );
        const coords = points.map((p: any) => [p.X(), p.Y()]);
        expect(coords).toContainEqual([1, 2]);
        expect(coords).toContainEqual([3, 4]);
    });
});

describe("an me in a graph", () => {
    test("is drawn at its anchor", async () => {
        const { board } = await draw(
            `<graph><me name="e" anchor="(1,2)">x^2</me></graph>`,
        );
        const texts = board.objectsList.filter((o: any) => o.elType === "text");
        const at = texts.map((t: any) => [t.X(), t.Y()]);
        expect(at).toContainEqual([1, 2]);
    });
});

describe("a substitute and a convertSetToList in a graph", () => {
    test("are drawn at their anchors, as the math DoenetViewer's core makes of them", async () => {
        const { board } = await draw(
            `<graph><substitute anchor="(1,2)" match="x" replacement="y">x+1</substitute><convertSetToList anchor="(-3,4)">{1,2}</convertSetToList></graph>`,
        );
        const texts = board.objectsList.filter((o: any) => o.elType === "text");
        const at = texts.map((t: any) => [t.X(), t.Y()]);
        expect(at).toContainEqual([1, 2]);
        expect(at).toContainEqual([-3, 4]);
    });
});

describe("an error written in a graph", () => {
    test("is drawn after the graph, not in it, as DoenetViewer draws it", async () => {
        const { host } = await draw(`<graph name="g">
<group><foo/><point name="P">(1,2)</point></group>
</graph>`);

        const container = host.querySelector("#g-container")!;
        const errors = host.querySelector("#g-errors");
        expect(errors?.textContent).toMatch(/foo/);
        expect(container.textContent).not.toMatch(/foo/);
        // After the graph's container, as its sibling.
        expect(container.nextElementSibling).toBe(errors);
    });

    test("a graph with none makes no box for them", async () => {
        const { host } = await draw(
            `<graph name="g"><point name="P">(1,2)</point></graph>`,
        );
        expect(host.querySelector("#g-container")).not.toBeNull();
        expect(host.querySelector("#g-errors")).toBeNull();
    });
});
