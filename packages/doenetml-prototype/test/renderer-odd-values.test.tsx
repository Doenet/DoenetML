// @vitest-environment jsdom
/**
 * A renderer handed a view value that is missing, null, NaN, empty, huge or
 * infinite, or no props at all, draws nothing for it, or what it draws with
 * no value, and does not throw: no error box in its place (criterion 5, no
 * crash from author input).
 *
 * Each case in `renderer-odd-values.json` is a document from the docs or
 * the spec that draws the component, and the changes to its view that
 * made the renderer throw before (`<prop>=<value>`, `props={}`,
 * `children=[]`), found by loading every component's documents and
 * changing each of its props in turn.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element, loadGraphRenderers } from "../src/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";
import CASES from "./renderer-odd-values.json";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
// jsdom has none of these; JSXGraph and the inputs listen through them.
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

const VALUES: Record<string, unknown> = {
    null: null,
    undefined: undefined,
    NaN: NaN,
    empty: "",
    huge: 1e308,
    "-Inf": -Infinity,
};

/** `view` with `mutation` made to its element `index`. */
function changed(view: any, index: number, mutation: string) {
    const v = structuredClone(view);
    const element = v.elements[index];
    if (mutation === "props={}") element.data.props = {};
    else if (mutation === "children=[]") element.children = [];
    else {
        const [prop, value] = mutation.split("=");
        element.data.props[prop] = VALUES[value];
    }
    return v;
}

/** The renderers that threw drawing `view`: their error boxes' text. */
async function thrown(view: any) {
    const store = createDoenetStore();
    store.dispatch(_dastReducerActions._setFlatDastRoot(view));
    const host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    const logged = vi.spyOn(console, "error").mockImplementation(() => {});
    await act(async () => {
        root.render(
            <Provider store={store}>
                <Element id={0} ancestors="" annotation="original" />
            </Provider>,
        );
    });
    const boxes = [...host.querySelectorAll("[data-doenet-error]")]
        .map((box) => box.textContent ?? "")
        .filter((text) => text.includes("could not be shown"));
    await act(async () => root.unmount());
    host.remove();
    logged.mockRestore();
    return boxes;
}

describe("a renderer handed an odd view value", () => {
    for (const { name, doenetML, mutations } of CASES) {
        it(`<${name}>: ${mutations.join(", ")}`, async () => {
            const bridge = await loadCellsDocument(
                normalizeDocumentDast(lezerToDast(doenetML)),
            );
            const view = bridge.flatDast();
            const index = view.elements.findIndex(
                (e: any) => e?.type === "element" && e.name === name,
            );
            expect(index).toBeGreaterThanOrEqual(0);
            for (const mutation of mutations) {
                expect(
                    await thrown(changed(view, index, mutation)),
                    mutation,
                ).toEqual([]);
            }
        });
    }
});
