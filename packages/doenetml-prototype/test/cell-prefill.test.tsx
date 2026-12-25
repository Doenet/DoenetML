// @vitest-environment jsdom
/**
 * A cell that holds nothing, or only white space, draws its `prefill`
 * (tabular.cell-prefill), as DoenetViewer's `cell.tsx` draws `SVs.text`
 * for a cell with no children; one that holds something draws that.
 * The spec's cases check the core's `text`, not what is drawn.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { afterEach, beforeAll, describe, expect, it } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
(globalThis as any).IntersectionObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
};

beforeAll(async () => {
    await initCellsCore(
        readFileSync(
            resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
});

let unmount: (() => void) | undefined;
afterEach(() => {
    unmount?.();
    unmount = undefined;
});

/** Draw `source` through the cells core; its container. */
async function draw(source: string) {
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(source)),
    );
    const flat = bridge.flatDast();
    const store = createDoenetStore();
    store.dispatch(_dastReducerActions._setFlatDastRoot(flat));
    const container = document.createElement("div");
    document.body.append(container);
    const root = createRoot(container);
    await act(async () => {
        root.render(
            <Provider store={store}>
                {flat.children
                    .filter((c: any) => typeof c === "object" && "id" in c)
                    .map((c: any) => (
                        <Element key={c.id} id={c.id} ancestors="" />
                    ))}
            </Provider>,
        );
    });
    unmount = () => {
        act(() => root.unmount());
        container.remove();
    };
    return container;
}

describe("a cell's prefill", () => {
    it("is drawn in a cell written with nothing inside", async () => {
        const el = await draw(
            `<tabular><row><cell prefill="7"/><cell prefill="x">y</cell></row></tabular>`,
        );
        const cells = [...el.querySelectorAll("td")].map((c) => c.textContent);
        expect(cells).toEqual(["7", "y"]);
    });

    // Known failure (`it.fails`): the cells core sends a cell holding
    // only white space no `text`, so there is no prefill to draw; the
    // renderer draws it once the core sends it (a core row, with S).
    it.fails("is drawn in a cell holding only white space", async () => {
        const el = await draw(
            `<tabular><row><cell prefill="7"> </cell><cell prefill="x">\n</cell></row></tabular>`,
        );
        const cells = [...el.querySelectorAll("td")].map((c) => c.textContent);
        expect(cells).toEqual(["7", "x"]);
    });

    it("leaves an empty cell with no prefill empty, and draws a cell's own content", async () => {
        const el = await draw(
            `<tabular><row><cell/><cell prefill="x"><number>3</number></cell></row></tabular>`,
        );
        const cells = [...el.querySelectorAll("td")].map((c) => c.textContent);
        expect(cells).toEqual(["", "3"]);
    });
});
