// @vitest-environment jsdom
import React, { act } from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { expect, it } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";
(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
/**
 * An input's own `<label>` child, which the view sends apart as an element
 * (`labelElementId`), is drawn in the input's `<label for>` as
 * `DoenetViewer`'s label renderer draws it: a span holding its markup.
 */
it("draws an input's own label with its markup, in DoenetViewer's span", async () => {
    (process.env as any).browser = "1";
    await import("../src/index");
    const { createDoenetStore } = await import("../src/state/store");
    const { _dastReducerActions } =
        await import("../src/state/redux-slices/dast");
    const { Element } = await import("../src/renderers");
    await initCellsCore(
        readFileSync(
            resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
    const b = await loadCellsDocument(
        normalizeDocumentDast(
            lezerToDast(
                `<p><textInput name="t"><label>Name <em>y</em></label></textInput></p>`,
            ),
        ) as any,
    );
    const r = b.flatDast();
    const store = createDoenetStore();
    store.dispatch(_dastReducerActions._setFlatDastRoot(r as any));
    const c = document.createElement("div");
    const root = createRoot(c);
    await act(() =>
        root.render(
            <Provider store={store}>
                <Element
                    id={r.children[0].id}
                    ancestors=""
                    annotation="original"
                />
            </Provider>,
        ),
    );
    await act(() => new Promise((res) => setTimeout(res, 50)));
    const label = c.querySelector("#t > label[for='t_input']")!;
    expect(label.children.length).toBe(1);
    const span = label.children[0];
    expect(span.tagName).toBe("SPAN");
    expect(span.textContent).toBe("Name y");
    expect(span.querySelector("em")?.textContent).toBe("y");
    await act(() => root.unmount());
});
