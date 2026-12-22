// @vitest-environment jsdom
/**
 * The host's `fetchExternalDoenetML` (#3996): what a `copy="doenet:…"`
 * names is fetched and put in before the cells worker loads the document,
 * as `DoenetViewer`'s core does, and the document shows it.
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
import { createDoenetStore } from "../src/state/store";
import { dastActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { defaultFlags } from "../src/DoenetML";
import { defaultHost } from "../src/host";
// The cells worker is read from its source, as the worker's own tests do.
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

const packages = resolve(__dirname, "../..");

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

async function render(
    source: string,
    fetchExternalDoenetML?: (uri: string) => Promise<string>,
) {
    const store = createDoenetStore({
        host: { ...defaultHost, fetchExternalDoenetML },
    });
    store.instance.worker = new CellsCoreWorker() as any;
    await store.dispatch(
        dastActions.setSourceAndStartWorker({ source, flags: defaultFlags }),
    );
    return renderToString(
        <Provider store={store}>
            <Element id={0} ancestors="" annotation="original" />
        </Provider>,
    );
}

describe("a reference to external DoenetML", () => {
    it("shows what the host's fetchExternalDoenetML gives", async () => {
        const fetch = vi.fn(async () => `<p>From elsewhere</p>`);
        const html = await render(`<p copy="doenet:abc" />`, fetch);
        expect(fetch).toHaveBeenCalledWith("doenet:abc");
        expect(html).toContain("From elsewhere");
    });

    it("is not fetched without one", async () => {
        const html = await render(`<p copy="doenet:abc" />`);
        expect(html).not.toContain("From elsewhere");
    });
});
