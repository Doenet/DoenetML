// @vitest-environment jsdom
/**
 * A renderer that throws shows an error box in its own place, and the rest
 * of the page is still drawn.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { TEXT_MODE_COMPONENTS } from "../src/renderers/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

/** Whether the error box itself throws, for the case that tests it. */
const errorBox = vi.hoisted(() => ({ breaks: false }));
vi.mock("../src/renderers/error", async (importOriginal) => {
    const real =
        await importOriginal<typeof import("../src/renderers/error")>();
    return {
        ...real,
        DastErrorComponent: (props: any) => {
            if (errorBox.breaks) throw new Error("no box");
            return <real.DastErrorComponent {...props} />;
        },
    };
});

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
const packages = resolve(__dirname, "../..");
const store = createDoenetStore();
const em = TEXT_MODE_COMPONENTS.em!;
const drawEm = em.component;

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

afterEach(() => {
    em.component = drawEm;
    errorBox.breaks = false;
    vi.restoreAllMocks();
});

describe("a renderer that throws", () => {
    it("is an error box in its place; the rest of the page is drawn", async () => {
        vi.spyOn(console, "error").mockImplementation(() => {});
        em.component = () => {
            throw new Error("no ink");
        };
        const bridge = await loadCellsDocument(
            normalizeDocumentDast(
                lezerToDast(`<p>Before <em>x</em> after</p><p>Next</p>`),
            ),
        );
        store.dispatch(_dastReducerActions._setFlatDastRoot(bridge.flatDast()));
        const container = document.createElement("div");
        const root = createRoot(container);
        await act(async () => {
            root.render(
                <Provider store={store}>
                    <Element id={0} ancestors="" annotation="original" />
                </Provider>,
            );
        });
        const box = container.querySelector("[data-doenet-error]");
        expect(box?.textContent).toBe("Error: <em> could not be shown: no ink");
        expect(box?.closest(".para")?.textContent).toBe(
            "Before Error: <em> could not be shown: no ink after",
        );
        expect(container.textContent).toContain("Next");
        await act(async () => root.unmount());
    });

    /** Draw `<p>Before <em>x</em> after</p><p>Next</p>` with `<em>`'s
     * renderer throwing `thrown`, and return the page. */
    async function drawThrowing(thrown: () => unknown) {
        vi.spyOn(console, "error").mockImplementation(() => {});
        em.component = () => {
            throw thrown();
        };
        const bridge = await loadCellsDocument(
            normalizeDocumentDast(
                lezerToDast(`<p>Before <em>x</em> after</p><p>Next</p>`),
            ),
        );
        store.dispatch(_dastReducerActions._setFlatDastRoot(bridge.flatDast()));
        const container = document.createElement("div");
        const root = createRoot(container);
        await act(async () => {
            root.render(
                <Provider store={store}>
                    <Element id={0} ancestors="" annotation="original" />
                </Provider>,
            );
        });
        return { container, unmount: () => act(async () => root.unmount()) };
    }

    it("shows a box for whatever it throws, even what cannot be made text", async () => {
        for (const thrown of [
            () => ({
                toString() {
                    throw new Error("no text");
                },
            }),
            () =>
                Object.defineProperty(new Error(), "message", {
                    get() {
                        throw new Error("no message");
                    },
                }),
            () => null,
        ]) {
            const { container, unmount } = await drawThrowing(thrown);
            const box = container.querySelector("[data-doenet-error]");
            expect(box?.textContent).toMatch(
                /^Error: <em> could not be shown: /,
            );
            expect(box?.closest(".para")?.textContent).toMatch(
                /^Before .* after$/,
            );
            expect(container.textContent).toContain("Next");
            await unmount();
        }
    });

    it("is a plain error message in its place when its error box throws too", async () => {
        errorBox.breaks = true;
        const { container, unmount } = await drawThrowing(
            () => new Error("no ink"),
        );
        const box = container.querySelector("[data-doenet-error]");
        expect(box?.textContent).toBe("Error: <em> could not be shown: no ink");
        expect(box?.closest(".para")?.textContent).toBe(
            "Before Error: <em> could not be shown: no ink after",
        );
        expect(container.textContent).toContain("Next");
        await unmount();
    });
});
