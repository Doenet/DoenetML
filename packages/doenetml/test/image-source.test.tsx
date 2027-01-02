// @vitest-environment jsdom
/**
 * An image whose source is `doenet:<id>` shows the image of the host's
 * media library (#2920), as `DoenetViewer`'s `getUrlForImage`: the host's
 * `doenetImagesUrl` and the id. Another `doenet:` form is a placeholder;
 * a URL is used as it is.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { afterEach, beforeAll, beforeEach, expect, test } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { defaultHost } from "../src/host";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

beforeAll(async () => {
    await initCellsCore(
        readFileSync(
            resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
});

let container: HTMLDivElement;
let root: Root;
beforeEach(() => {
    container = document.createElement("div");
    document.body.appendChild(container);
    root = createRoot(container);
});
afterEach(() => {
    act(() => root.unmount());
    container.remove();
});

async function open(source: string, doenetImagesUrl?: string) {
    const store = createDoenetStore({
        host: { ...defaultHost, doenetImagesUrl },
    });
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(source)),
    );
    const flat = bridge.flatDast();
    store.dispatch(_dastReducerActions._setFlatDastRoot(flat as any));
    act(() =>
        root.render(
            <Provider store={store}>
                <Element
                    id={flat.children[0].id}
                    ancestors=""
                    annotation="original"
                />
            </Provider>,
        ),
    );
}

const SOURCE = `
<image name="lib" source="doenet:abc123"><shortDescription>Library</shortDescription></image>
<image name="legacy" source="doenet:cid=abc"><shortDescription>Legacy</shortDescription></image>
<image name="web" source="https://example.com/x.png"><shortDescription>Web</shortDescription></image>`;

test("a doenet: source is an image of Doenet's media library", async () => {
    await open(SOURCE);
    expect(container.querySelector("img#lib")?.getAttribute("src")).toBe(
        "https://media.doenet.org/images/abc123",
    );
    expect(container.querySelector("img#legacy")).toBeNull();
    // As the current viewer: a box holding its short description.
    expect(container.querySelector("div#legacy")?.textContent).toBe("Legacy");
    expect(container.querySelector("img#web")?.getAttribute("src")).toBe(
        "https://example.com/x.png",
    );
});

test("the host's doenetImagesUrl serves the media library", async () => {
    await open(SOURCE, "https://media.example.org/");
    expect(container.querySelector("img#lib")?.getAttribute("src")).toBe(
        "https://media.example.org/abc123",
    );
});
