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
 * An input written in an `<m>` keeps its label for a screen reader only, as
 * `DoenetViewer`'s does (its `InMathSlotContext`): the expression names the
 * input. An input outside an expression keeps its visible label.
 */
it("keeps the label of an input in an m's slot for a screen reader only", async () => {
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
                `<p><m name="a">x = <mathInput name="mi"><label>Answer</label></mathInput></m> ` +
                    `<mathInput name="out"><label>Outside</label></mathInput></p>`,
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
    const inSlot = c.querySelector(".doenet-math-slot label[for='mi_input']")!;
    expect(inSlot).not.toBeNull();
    expect(inSlot.className).toBe("visually-hidden");
    expect(inSlot.textContent).toBe("Answer");
    expect((inSlot as HTMLElement).style.marginInlineEnd).toBe("");
    const outside = c.querySelector("label[for='out_input']")!;
    expect(outside.className).toBe("");
    expect((outside as HTMLElement).style.marginInlineEnd).toBe("2px");
    await act(() => root.unmount());
});
