// @vitest-environment jsdom
/**
 * A paragraph is drawn as `DoenetViewer` draws it: `div.para` with the
 * paragraph role, except the one that leads a list item, which is
 * presentational and sits level with the item's marker.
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
import { Element } from "../src/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

const packages = resolve(__dirname, "../..");
const store = createDoenetStore();

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

async function render(source: string) {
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

describe("a paragraph", () => {
    it("has the paragraph role, but leading a list item is presentational", async () => {
        const doc = await render(
            `<p name="a">Alone</p>
<ol><li><p name="lead">Leads</p><p name="next">Follows</p></li>
<li>Text first <p name="inner">After text</p></li></ol>`,
        );
        const role = (name: string) => {
            const p = doc.querySelector(`#${name}`)!;
            expect(p.className).toBe("para");
            return p.getAttribute("role");
        };
        expect(role("a")).toBe("paragraph");
        expect(role("lead")).toBe("presentation");
        expect(
            (doc.querySelector("#lead") as HTMLElement).style.marginTop,
        ).toBe("0px");
        expect(role("next")).toBe("paragraph");
        expect(role("inner")).toBe("paragraph");
    });
});
