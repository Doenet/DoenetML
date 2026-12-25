// @vitest-environment jsdom
/**
 * A container's own style (`styleNumber`) colors its words, as
 * `DoenetViewer`'s `p.tsx`, `section.tsx`, `alert.tsx`, `em.tsx`,
 * `boolean.tsx` and `containerInline`/`containerBlock` do: the spec's
 * inheritance cases ("a paragraph's style colors its own words and
 * everything drawn in it", "an alert, an emphasis and a span take the style
 * around them, or their own") check the core's `selectedStyle`, and these
 * check that the renderers draw it. Drawn on the cells core.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { afterEach, beforeAll, describe, expect, it } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
(globalThis as any).IntersectionObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
};

beforeAll(async () => {
    await initCellsCore(
        readFileSync(
            resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
});

let unmount: (() => void) | undefined;
afterEach(() => {
    unmount?.();
    unmount = undefined;
});

/** Draw `source` through the cells core; its container. */
async function draw(source: string) {
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(source)),
    );
    const flat = bridge.flatDast();
    const store = createDoenetStore();
    store.dispatch(_dastReducerActions._setFlatDastRoot(flat));
    const container = document.createElement("div");
    document.body.append(container);
    const root = createRoot(container);
    await act(async () => {
        root.render(
            <Provider store={store}>
                {flat.children
                    .filter((c: any) => typeof c === "object" && "id" in c)
                    .map((c: any) => (
                        <Element key={c.id} id={c.id} ancestors="" />
                    ))}
            </Provider>,
        );
    });
    unmount = () => {
        act(() => root.unmount());
        container.remove();
    };
    return container;
}

/** The color `id`'s element is drawn in, by its own style. */
const color = (container: HTMLElement, id: string) =>
    container.querySelector<HTMLElement>(`#${id}`)!.style.color;

/** Style 2's text color, `#D4042D`, as jsdom reports it. */
const RED = "rgb(212, 4, 45)";
/** Style 3's, `#BE5A0E`. */
const ORANGE = "rgb(190, 90, 14)";

describe("a container's style colors its words", () => {
    it("draws a paragraph in its style, and one without its own style in none", async () => {
        const c = await draw(
            `<p name="p" styleNumber="2">hello <text name="t">a</text></p><p name="q">plain</p>`,
        );
        expect(color(c, "p")).toBe(RED);
        expect(color(c, "t")).toBe(RED);
        expect(color(c, "q")).toBe("");
    });

    it("draws a div, an alert, an emphasis and a span in the style around them, or their own", async () => {
        const c =
            await draw(`<div name="d" styleNumber="3">dw <alert name="a">al</alert> <em name="e">em</em> <span name="sp">sp</span>
  <em name="e2" styleNumber="2">em2</em></div>
<alert name="a2" styleNumber="2">x</alert>`);
        expect(color(c, "d")).toBe(ORANGE);
        expect(color(c, "a")).toBe(ORANGE);
        expect(color(c, "e")).toBe(ORANGE);
        expect(color(c, "sp")).toBe(ORANGE);
        expect(color(c, "e2")).toBe(RED);
        expect(color(c, "a2")).toBe(RED);
    });

    it("draws a section in its style", async () => {
        const c = await draw(
            `<section name="s" styleNumber="2"><p>words</p></section>`,
        );
        expect(color(c, "s")).toBe(RED);
    });

    it("draws a boolean in its style", async () => {
        const c = await draw(
            `<boolean name="b" styleNumber="2">true</boolean>`,
        );
        expect(color(c, "b")).toBe(RED);
    });
});
