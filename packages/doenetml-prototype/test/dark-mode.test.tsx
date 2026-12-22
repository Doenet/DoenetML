// @vitest-environment jsdom
/**
 * The document's theme follows the `darkMode` setting (#2929): the
 * viewer's frame names it in `data-theme`, which the document's colors
 * (`layout.css`, DoenetML.css's `[data-theme="dark"]`) follow. How the
 * setting picks the theme is `instances.test.tsx`'s.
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
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { globalActions } from "../src/state/redux-slices/global";
import { Element } from "../src/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

const packages = resolve(__dirname, "../..");
const store = createDoenetStore();

function documentTheme() {
    const html = renderToString(
        <Provider store={store}>
            <Element id={0} ancestors="" annotation="original" />
        </Provider>,
    );
    return html.match(/<div class="doenet-viewer" data-theme="(\w+)"/)?.[1];
}

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast("<p>Hello</p>")),
    );
    store.dispatch(_dastReducerActions._setFlatDastRoot(bridge.flatDast()));
});

describe("the document's theme", () => {
    it("is named on the viewer's frame, as the store's dark mode says", async () => {
        await store.dispatch(globalActions.setDarkMode(true));
        expect(documentTheme()).toBe("dark");
        await store.dispatch(globalActions.setDarkMode(false));
        expect(documentTheme()).toBe("light");
    });
});
