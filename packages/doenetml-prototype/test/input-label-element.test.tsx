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
    // The input renderers load when first drawn (`lazy-renderers.ts`);
    // this test draws at once, so it loads them first.
    await (await import("../src/renderers")).loadAllLazyRenderers();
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

/**
 * A `<label for>` written apart from its input is drawn where it is
 * written as `DoenetViewer`'s: a `<label>` whose `htmlFor` is the input's
 * field; and a math input's MathQuill textarea names it first in its
 * `aria-labelledby`, before its own math description (#2927).
 */
it("draws a <label for> written apart as DoenetViewer's, naming a math input's textarea", async () => {
    (process.env as any).browser = "1";
    await import("../src/index");
    // The input renderers load when first drawn (`lazy-renderers.ts`);
    // this test draws at once, so it loads them first.
    await (await import("../src/renderers")).loadAllLazyRenderers();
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
                `<p name="p2a"><label for="$mi2">External label for math:</label></p>
<p name="p2b"><mathInput name="mi2" prefill="y^3" /></p>`,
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
                {r.children
                    .filter((ch: any) => typeof ch !== "string")
                    .map((ch: any) => (
                        <Element
                            key={ch.id}
                            id={ch.id}
                            ancestors=""
                            annotation="original"
                        />
                    ))}
            </Provider>,
        ),
    );
    await act(() => new Promise((res) => setTimeout(res, 50)));
    const label = c.querySelector("label[for='mi2_input']")!;
    expect(label).not.toBeNull();
    expect(label.textContent).toBe("External label for math:");
    expect(label.id).not.toBe("");
    const ids = (
        c.querySelector("#mi2 textarea")?.getAttribute("aria-labelledby") ?? ""
    ).split(" ");
    expect(ids[0]).toBe(label.id);
    expect(ids.length).toBeGreaterThan(1);
    expect(new Set(ids).size).toBe(ids.length);
    await act(() => root.unmount());
});

/**
 * A text input in an expression's slot that nothing else names is named by
 * the expression it is a gap in, as `DoenetViewer`'s core names it
 * (Input.js `describeAsMathBlank`) and as a mathInput in a slot is.
 */
it("names a text input in a slot by the expression it is a gap in, unless something else names it", async () => {
    (process.env as any).browser = "1";
    await import("../src/index");
    // The input renderers load when first drawn (`lazy-renderers.ts`);
    // this test draws at once, so it loads them first.
    await (await import("../src/renderers")).loadAllLazyRenderers();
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
                `<me>x = <textInput name="t" /></me><me>y = <textInput name="u"><label>why</label></textInput></me><me>z = <textInput name="v"><shortDescription>zed</shortDescription></textInput></me>`,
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
                <Element id={0} ancestors="" annotation="original" />
            </Provider>,
        ),
    );
    await act(() => new Promise((res) => setTimeout(res, 50)));
    expect(c.querySelector("#t_input")!.getAttribute("aria-label")).toBe(
        "x = blank",
    );
    // Its label names it, or its own short description does.
    expect(c.querySelector("#u_input")!.getAttribute("aria-label")).toBeNull();
    expect(c.querySelector("#v_input")!.getAttribute("aria-label")).toBe("zed");
    await act(() => root.unmount());
});
