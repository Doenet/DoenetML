// @vitest-environment jsdom
/**
 * A renderer that throws shows an error box in its own place, and the rest
 * of the page is still drawn.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { TEXT_MODE_COMPONENTS } from "../src/renderers/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
const packages = resolve(__dirname, "../..");
const store = createDoenetStore();
const em = TEXT_MODE_COMPONENTS.em!;
const drawEm = em.component;

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

afterEach(() => {
    em.component = drawEm;
    vi.restoreAllMocks();
});

describe("a renderer that throws", () => {
    it("is an error box in its place; the rest of the page is drawn", async () => {
        vi.spyOn(console, "error").mockImplementation(() => {});
        em.component = () => {
            throw new Error("no ink");
        };
        const bridge = await loadCellsDocument(
            normalizeDocumentDast(
                lezerToDast(`<p>Before <em>x</em> after</p><p>Next</p>`),
            ),
        );
        store.dispatch(_dastReducerActions._setFlatDastRoot(bridge.flatDast()));
        const container = document.createElement("div");
        const root = createRoot(container);
        await act(async () => {
            root.render(
                <Provider store={store}>
                    <Element id={0} ancestors="" annotation="original" />
                </Provider>,
            );
        });
        const box = container.querySelector(".dast-error");
        expect(box?.getAttribute("role")).toBe("alert");
        expect(box?.textContent).toBe("<em> could not be shown: no ink");
        expect(box?.closest(".para")?.textContent).toBe(
            "Before <em> could not be shown: no ink after",
        );
        expect(container.textContent).toContain("Next");
        await act(async () => root.unmount());
    });
});
