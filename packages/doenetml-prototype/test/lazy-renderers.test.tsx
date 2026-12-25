// @vitest-environment jsdom
/**
 * The renderers in chunks of their own (`src/renderers/lazy-renderers.ts`):
 * a load of a source that may draw one starts loading it, and once the
 * loads it started have settled the renderer draws on the first frame it
 * is in, with no fallback, as `renderToString` (which draws a boundary's
 * fallback for anything that suspends) shows. One the source doesn't name
 * stays unloaded until it is drawn.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { renderToString } from "react-dom/server";
import { Provider } from "react-redux";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import * as mainChunkRenderers from "../src/renderers/doenet";
import {
    LAZY_RENDERERS,
    loadLazyRenderer,
    lazyRenderersSettled,
    preloadRenderersFor,
    preloadRenderersForDast,
} from "../src/renderers/lazy-renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

const packages = resolve(__dirname, "../..");

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

async function draw(source: string) {
    const store = createDoenetStore();
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(source)),
    );
    store.dispatch(_dastReducerActions._setFlatDastRoot(bridge.flatDast()));
    const container = document.createElement("div");
    container.innerHTML = renderToString(
        <Provider store={store}>
            <Element id={0} ancestors="" annotation="original" />
        </Provider>,
    );
    return container;
}

describe("which renderers a source preloads", () => {
    it("names each renderer by its tags, in any case, and an answer's inputs", async () => {
        // Loads that fail, so nothing stays loaded for the tests below.
        const spies = {
            MathInput: vi
                .spyOn(LAZY_RENDERERS.MathInput, "load")
                .mockRejectedValue(new Error("not loaded in this test")),
            ChoiceInput: vi
                .spyOn(LAZY_RENDERERS.ChoiceInput, "load")
                .mockRejectedValue(new Error("not loaded in this test")),
        };
        const preloaded = async (source: string) => {
            preloadRenderersFor(source);
            await lazyRenderersSettled();
            const names = Object.entries(spies)
                .filter(([, spy]) => spy.mock.calls.length > 0)
                .map(([name]) => name);
            for (const spy of Object.values(spies)) spy.mockClear();
            return names;
        };
        try {
            // Not a word, nor a tag that only starts like one.
            expect(
                await preloaded("<p>No <mathInputs/> here: mathInput</p>"),
            ).toEqual([]);
            expect(await preloaded("<MathInput/>")).toEqual(["MathInput"]);
            expect(await preloaded("<matrixInput numRows='2'/>")).toEqual([
                "MathInput",
            ]);
            expect(
                await preloaded("<choiceinput><choice/></choiceinput>"),
            ).toEqual(["ChoiceInput"]);
            expect(await preloaded("<answer>x</answer>")).toEqual([
                "MathInput",
                "ChoiceInput",
            ]);
        } finally {
            for (const spy of Object.values(spies)) spy.mockRestore();
        }
    });
});

describe("a preloaded renderer", () => {
    it("draws on the first frame once the loads have settled", async () => {
        const source = `<p><mathInput name="mi" prefill="x+1" /></p>`;
        // Nothing has loaded it yet: drawn now, the input is its
        // boundary's fallback, nothing.
        const before = await draw(source);
        expect(before.querySelector("#mi")).toBeNull();
        preloadRenderersFor(source);
        await lazyRenderersSettled();
        const after = await draw(source);
        // On a server, the input is its value.
        expect(after.querySelector("#mi")?.textContent).toBe("x + 1");
    });

    it("draws on the first frame, as one of the map's entries", async () => {
        const source = `<matching name="m" shuffleOrder="false"><match><premise>a</premise><response>1</response></match></matching>`;
        expect((await draw(source)).querySelector("#m")).toBeNull();
        preloadRenderersFor(source);
        await lazyRenderersSettled();
        const doc = await draw(source);
        expect(doc.querySelector("#m")).not.toBeNull();
        expect(doc.textContent).toContain("a");
    });

    it("is preloaded for an answer in a DAST, which makes its own input", async () => {
        const source = `<answer name="a"><choice credit="1">yes</choice><choice>no</choice></answer>`;
        preloadRenderersForDast(normalizeDocumentDast(lezerToDast(source)));
        await lazyRenderersSettled();
        const doc = await draw(source);
        // The choice input the answer makes, drawn.
        expect(doc.querySelector("#a .choice-input")).not.toBeNull();
    });
});

// Last: it loads every renderer.
describe("the lazy renderers", () => {
    it("are each drawn for the renderer map's tags that name it", () => {
        expect([...LAZY_RENDERERS.Matching.tags]).toEqual([
            "matching",
            "cardsort",
        ]);
        expect([...LAZY_RENDERERS.MathInput.tags].sort()).toEqual([
            "answer",
            "mathinput",
            "matrixinput",
        ]);
        for (const [name, { tags }] of Object.entries(LAZY_RENDERERS)) {
            expect(tags.size, name).toBeGreaterThan(0);
        }
    });

    it("each load their module's export of their name", async () => {
        for (const name of Object.keys(LAZY_RENDERERS)) {
            expect(typeof (await loadLazyRenderer(name)), name).toBe(
                "function",
            );
        }
    });

    it("are not exported with the main chunk's renderers, where an import would bring them back", () => {
        for (const name of Object.keys(LAZY_RENDERERS)) {
            expect(mainChunkRenderers, name).not.toHaveProperty(name);
        }
    });
});
