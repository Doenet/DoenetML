// @vitest-environment jsdom
/**
 * A board fits its box when the page changes the box's size (a phone turned,
 * a panel of controls moved above the board), and keeps its bounds: the core
 * is told of no pan or zoom.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { afterEach, beforeAll, expect, test } from "vitest";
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
const observers: { callback: () => void; target?: Element_ }[] = [];
type Element_ = globalThis.Element;
(globalThis as any).ResizeObserver = class {
    entry: { callback: () => void; target?: Element_ };
    constructor(callback: () => void) {
        this.entry = { callback };
        observers.push(this.entry);
    }
    observe(target: Element_) {
        this.entry.target = target;
    }
    unobserve() {}
    disconnect() {
        this.entry.target = undefined;
    }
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

test("a board fits its box, and keeps its bounds", async () => {
    const store = createDoenetStore();
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(`<graph/>`)),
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
    const box = host.querySelector<HTMLElement>(".jxgbox")!;
    const resize = (width: number, height: number) => {
        Object.defineProperty(box, "clientWidth", {
            value: width,
            configurable: true,
        });
        Object.defineProperty(box, "clientHeight", {
            value: height,
            configurable: true,
        });
        act(() =>
            observers
                .filter((o) => o.target === box)
                .forEach((o) => o.callback()),
        );
    };
    for (const size of [334, 280]) {
        resize(size, size);
        expect([board.canvasWidth, board.canvasHeight]).toEqual([size, size]);
        expect(board.getBoundingBox()).toEqual([-10, 10, 10, -10]);
    }
    // Hidden, it keeps the size it had.
    resize(0, 0);
    expect(board.canvasWidth).toBe(280);
});
