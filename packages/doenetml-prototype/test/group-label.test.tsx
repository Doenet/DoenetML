// @vitest-environment jsdom
/**
 * An input of several controls (a number line, an orbital diagram) is a
 * group named by its own label, drawn with its markup, and by a
 * `<label for>` written apart from it, else by its short description. A
 * Parsons problem's label is drawn with its markup too. From the cells
 * core's view.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { afterEach, beforeAll, describe, expect, test } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element, loadAllLazyRenderers } from "../src/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const packages = resolve(__dirname, "../..");

beforeAll(async () => {
    await loadAllLazyRenderers();
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

let unmount: (() => void) | undefined;
afterEach(() => {
    unmount?.();
    unmount = undefined;
});

/** Draws `source`, as a page in a browser does, and gives what it is
 * drawn in. */
async function draw(source: string): Promise<HTMLElement> {
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(source)),
    );
    const flat = bridge.flatDast();
    const store = createDoenetStore();
    store.dispatch(_dastReducerActions._setFlatDastRoot(flat));
    const page = {
        ...store,
        getState: () => {
            const state = store.getState();
            return {
                ...state,
                global: { ...state.global, renderingOnServer: false },
            };
        },
    };
    const host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    unmount = () => {
        act(() => root.unmount());
        host.remove();
    };
    await act(async () =>
        root.render(
            <Provider store={page as any}>
                {flat.children
                    .filter((child: any) => typeof child === "object")
                    .map((child: any) => (
                        <Element
                            key={child.id}
                            id={child.id}
                            ancestors=""
                            annotation="original"
                        />
                    ))}
            </Provider>,
        ),
    );
    return host;
}

/** The text of what names `element`, by id. */
function namedBy(element: Element | null) {
    return element
        ?.getAttribute("aria-labelledby")
        ?.split(" ")
        .map((id) => document.getElementById(id)?.textContent);
}

describe.each(["subsetOfRealsInput", "orbitalDiagramInput"])("%s", (tag) => {
    test("is named by its own label, drawn with its markup", async () => {
        const host = await draw(
            `<${tag} name="i"><label>Pick <em>some</em></label><shortDescription>S</shortDescription></${tag}>`,
        );
        const input = host.querySelector("#i");
        expect(input?.getAttribute("role")).toBe("group");
        expect(namedBy(input)).toEqual(["Pick some"]);
        expect(host.querySelector("#i-label em")?.textContent).toBe("some");
        expect(input?.getAttribute("aria-description")).toBe("S");
    });

    test("is named by a label for it written apart", async () => {
        const host = await draw(
            `<p><label for="$i">Choose</label></p><${tag} name="i"/>`,
        );
        const input = host.querySelector("#i");
        expect(input?.getAttribute("role")).toBe("group");
        expect(namedBy(input)).toEqual(["Choose"]);
    });

    test("with no label, is named by its short description", async () => {
        const host = await draw(
            `<${tag} name="i"><shortDescription>S</shortDescription></${tag}>`,
        );
        const input = host.querySelector("#i");
        expect(input?.getAttribute("role")).toBe("group");
        expect(input?.getAttribute("aria-label")).toBe("S");
        expect(input?.hasAttribute("aria-labelledby")).toBe(false);
    });

    test("with no name, is no group", async () => {
        const host = await draw(`<${tag} name="i"/>`);
        expect(host.querySelector("#i")?.hasAttribute("role")).toBe(false);
    });
});

test("a Parsons problem's label is drawn with its markup", async () => {
    const host = await draw(
        `<parsons name="p"><label>Sort <em>these</em></label><block>a</block></parsons>`,
    );
    expect(namedBy(host.querySelector("#p"))).toEqual(["Sort these"]);
    expect(host.querySelector("#p-label em")?.textContent).toBe("these");
});
