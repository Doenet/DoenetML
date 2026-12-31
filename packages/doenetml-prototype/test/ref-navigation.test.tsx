// @vitest-environment jsdom
/**
 * A `<ref>` to a section in a repeat scrolls to its own iteration's
 * section in the prototype (#2947): the cells bridge resolves the name
 * from where the ref is written, and the renderer links to that element
 * and scrolls it into view.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { createRoot } from "react-dom/client";
import { act } from "react";
import { Provider } from "react-redux";
import { beforeAll, describe, expect, it } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
// The bridge is not exported from the worker's build; it is read from its
// source, as the worker's own tests do.
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

// This file's documents share one store, as one page's document does.
const store = createDoenetStore();

const packages = resolve(__dirname, "../..");

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
// jsdom has no IntersectionObserver, which the visibility sensor uses.
(globalThis as any).IntersectionObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
};

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

describe("a ref to a section in a repeat", () => {
    it("goes to its own iteration's section", async () => {
        const bridge = await loadCellsDocument(
            normalizeDocumentDast(
                lezerToDast(`<repeatForSequence name="r" length="3">
<section name="sec"><title>Part $v</title><p>Body $v</p></section>
<p><ref to="$sec">go</ref></p></repeatForSequence>`),
            ),
        );
        const root = bridge.flatDast();
        store.dispatch(_dastReducerActions._setFlatDastRoot(root as any));
        const rootId = (root.children[0] as { id: number }).id;
        const sections = (root.elements as any[])
            .filter((e) => e?.name === "division")
            // Each section's html id: a repeat's instances share the name
            // `sec`, so none of them takes it (#3352).
            .map((e) => e.data.htmlId ?? `doenet-id-${e.data.id}`);
        expect(new Set(sections).size).toBe(3);
        expect(sections).toHaveLength(3);

        const container = document.createElement("div");
        document.body.appendChild(container);
        await act(async () => {
            createRoot(container).render(
                <Provider store={store}>
                    <Element id={rootId} ancestors="" annotation="original" />
                </Provider>,
            );
        });

        const links = [...container.querySelectorAll("a[href]")];
        expect(links).toHaveLength(3);
        // As DoenetViewer's, a click is left to go to its target, which
        // sets the page's hash, when no host scrolls for the document:
        // each link goes to its own iteration's section.
        const prevented = links.map(
            (link) =>
                !link.dispatchEvent(
                    new MouseEvent("click", {
                        bubbles: true,
                        cancelable: true,
                    }),
                ),
        );
        expect(prevented).toEqual([false, false, false]);
        expect(links.map((a) => a.getAttribute("href"))).toEqual(
            sections.map((id) => `#${id}`),
        );
    });
});
