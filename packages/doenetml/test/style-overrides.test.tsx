// @vitest-environment jsdom
/**
 * A reader's style overrides (`DoenetML`'s `styleOverrides`, #2929), as
 * `DoenetViewer`'s: the document loads drawn with them, through the cells
 * worker, and a change after the load redraws it without reloading.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import type { ReaderStyleOverrides } from "@doenet/utils";
import { createDoenetStore } from "../src/state/store";
import { PageViewer } from "../src/viewer/page-viewer";
import { defaultFlags } from "../src/DoenetML";
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const packages = resolve(__dirname, "../..");
const store = createDoenetStore();
const host = document.createElement("div");
const root = createRoot(host);

// The words a point's style is described by, from its marker color.
const SOURCE = `<graph><point name="P">(1,2)</point></graph>
<p name="p">The $P.styleDescription point.</p>`;

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
    store.instance.worker = new CellsCoreWorker() as any;
    document.body.appendChild(host);
});
afterAll(async () => {
    await act(async () => root.unmount());
    host.remove();
});

async function draw(styleOverrides: ReaderStyleOverrides | null) {
    await act(async () => {
        root.render(
            <Provider store={store}>
                <PageViewer
                    source={SOURCE}
                    flags={defaultFlags}
                    darkMode="light"
                    styleOverrides={styleOverrides}
                />
            </Provider>,
        );
    });
}

const paragraph = () => host.querySelector("#p")?.textContent ?? "";

describe("a reader's style overrides", () => {
    it("draw the document from its load", async () => {
        await draw({ styles: { 1: { markerColor: "purple" } } });
        await vi.waitFor(() => expect(paragraph()).toBe("The purple point."));
    });

    it("redraw it when they change, without reloading it", async () => {
        const generation = store.instance.loadGeneration;
        // A fresh but equal object is no change.
        await draw({ styles: { 1: { markerColor: "purple" } } });
        await draw({ styles: { 1: { markerColor: "green" } } });
        await vi.waitFor(() => expect(paragraph()).toBe("The green point."));
        expect(store.instance.loadGeneration).toBe(generation);

        // None: the document's own style again.
        await draw(null);
        await vi.waitFor(() => expect(paragraph()).not.toMatch(/green|purple/));
        expect(store.instance.loadGeneration).toBe(generation);
    });
});
