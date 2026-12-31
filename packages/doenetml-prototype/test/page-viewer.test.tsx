// @vitest-environment jsdom
/**
 * The page viewer renders the document whatever the parser found in its
 * source. A warning (a deprecated tag, an attribute's case) never replaces
 * the document, and a syntax error shows as the cells core's box where it
 * is, beside the content around it, never as the parser's errors printed in
 * place of the document.
 *
 * The flat DAST comes from the cells core, as in `cells-prerender.test.tsx`;
 * the parser's errors are put in the store as `setSource` puts them.
 * `renderToString` runs no effect, so no worker is started.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { renderToString } from "react-dom/server";
import { Provider } from "react-redux";
import { beforeAll, describe, expect, it } from "vitest";
import {
    extractDastErrors,
    lezerToDast,
    normalizeDocumentDast,
} from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { _coreReducerActions } from "../src/state/redux-slices/core/slice";
import { PageViewer } from "../src/viewer/page-viewer";
import { defaultFlags } from "../src/DoenetML";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

// This file's documents share one store, as one page's document does.
const store = createDoenetStore();

const packages = resolve(__dirname, "../..");

async function renderPage(source: string, render?: boolean) {
    const dast = normalizeDocumentDast(lezerToDast(source));
    const parserErrors = extractDastErrors(dast);
    const bridge = await loadCellsDocument(dast);
    store.dispatch(_dastReducerActions._setDastErrors(parserErrors));
    store.dispatch(_dastReducerActions._setFlatDastRoot(bridge.flatDast()));
    const html = renderToString(
        <Provider store={store}>
            <PageViewer
                source={source}
                flags={defaultFlags}
                darkMode="light"
                render={render}
            />
        </Provider>,
    );
    return { html, parserErrors };
}

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

describe("the page viewer", () => {
    it("draws nothing with render={false}, as DoenetViewer's (#2918)", async () => {
        const source = `<text name="t">Hello</text>`;
        expect((await renderPage(source)).html).toContain("Hello");
        expect((await renderPage(source, false)).html).toBe("");
    });

    it("renders a document whose source has only warnings", async () => {
        const { html, parserErrors } = await renderPage(
            `<p>Values: <numberList name="v">1 2 3</numberList></p>
<graph xmax="5"><point>(1,2)</point></graph>`,
        );
        // The source does give the parser warnings, and only warnings.
        expect(parserErrors.length).toBeGreaterThan(0);
        expect(parserErrors.every((e) => e.error_type === "warning")).toBe(
            true,
        );
        expect(html).toMatch(/<div class="doenet-document"/);
        expect(html).toContain("Values:");
        expect(html).not.toContain("Error: [");
    });

    it("shows a syntax error as a box beside the content around it", async () => {
        const { html, parserErrors } = await renderPage(
            `<p>Before.</p>\n<p>Broken <math>x+</p>\n<p>After.</p>`,
        );
        expect(parserErrors.some((e) => e.error_type !== "warning")).toBe(true);
        expect(html).toMatch(/<div class="doenet-document"/);
        expect(html).toContain("Before.");
        expect(html).toContain("After.");
        expect(html).toMatch(
            /data-doenet-error=""[^>]*><b>Error<\/b>: (<!-- -->)?[^<]*has no closing tag/,
        );
        expect(html).not.toContain("Error: [");
    });

    it("shows why the core could not load a document, in place of it", async () => {
        // As `failLoad` leaves the store when the worker's load throws.
        store.dispatch(_coreReducerActions._setInErrorState(true));
        store.dispatch(
            _coreReducerActions._setLoadError(
                "Maximum call stack size exceeded",
            ),
        );
        const html = renderToString(
            <Provider store={store}>
                <PageViewer
                    source="<p/>"
                    flags={defaultFlags}
                    darkMode="light"
                />
            </Provider>,
        );
        store.dispatch(_coreReducerActions._setLoadError(null));
        store.dispatch(_coreReducerActions._setInErrorState(false));
        expect(html).toMatch(/<div class="doenet-load-failed" role="alert"/);
        expect(html).toContain("Maximum call stack size exceeded");
        expect(html).not.toContain("doenet-document");
    });
});
