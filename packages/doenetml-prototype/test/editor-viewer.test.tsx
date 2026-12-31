// @vitest-environment jsdom
/**
 * The editor on the cells core (exit criterion 3: each consumer loads a real
 * document through the API; #2919). `EditorViewer` renders its source with
 * the real cells worker, a consumer of the core API's document; an edit,
 * refreshed, renders the new source; and its language server is given the
 * cells core's WebAssembly, so its completions and diagnostics come from the
 * same core (`packages/lsp/test/cells-core.test.ts` runs that server).
 *
 * The code editor itself is replaced by a text area: it starts the language
 * server in a worker, which jsdom has not.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { EditorViewer } from "../src/editor/editor-viewer";
import { doenetGlobalConfig } from "../src/global-config";
// The cells worker is read from its source, as the worker's own tests do.
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";
// This file's documents share one store, as one page's document does.
const store = createDoenetStore();

// jsdom has no IntersectionObserver, which the visibility sensor uses.
(globalThis as any).IntersectionObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
};

const codeMirrorProps = vi.hoisted(() => ({
    last: null as null | Record<string, any>,
}));

vi.mock("@doenet/codemirror", () => ({
    CodeMirror(props: Record<string, any>) {
        codeMirrorProps.last = props;
        return (
            <textarea
                aria-label="DoenetML code editor"
                value={props.value}
                onChange={(e) => props.onChange?.(e.target.value)}
            />
        );
    },
}));

beforeAll(async () => {
    await initCellsCore(
        readFileSync(
            resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
});

const SOURCE = `<section name="sec"><title>Sums</title>
<p name="p">Two plus three is <number name="n">2+3</number>.</p>
</section>`;

describe("the editor on the cells core", () => {
    it("renders its source, and an edit once refreshed", async () => {
        const worker = new CellsCoreWorker();
        store.instance.worker = worker as any;
        (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
        const container = document.createElement("div");
        document.body.append(container);
        const root = createRoot(container);
        const onChange = vi.fn();
        try {
            await act(async () => {
                root.render(
                    <EditorViewer
                        doenetML={SOURCE}
                        onChange={onChange}
                        store={store}
                    />,
                );
            });
            await vi.waitFor(
                () =>
                    expect(container.textContent).toContain(
                        "Two plus three is 5.",
                    ),
                { timeout: 10_000 },
            );
            expect(container.textContent).toContain("Sums");

            // The language server is pointed at the cells core's
            // WebAssembly, beside its worker.
            expect(codeMirrorProps.last?.cellsWasmUrl).toBe(
                new URL(
                    "cells_wasm_bg.wasm",
                    doenetGlobalConfig.doenetCellsWorkerUrl!,
                ).href,
            );

            // An edit is not rendered until it is refreshed.
            const edited = SOURCE.replace("2+3", "2+3+4").replace(
                "Two plus three",
                "Two plus three plus four",
            );
            const textarea = container.querySelector("textarea")!;
            await act(async () => {
                const setValue = Object.getOwnPropertyDescriptor(
                    HTMLTextAreaElement.prototype,
                    "value",
                )!.set!;
                setValue.call(textarea, edited);
                textarea.dispatchEvent(new Event("input", { bubbles: true }));
            });
            expect(onChange).toHaveBeenLastCalledWith(edited);
            expect(container.textContent).toContain("Two plus three is 5.");

            // DoenetViewer's editor's "Update" button.
            const refresh = container.querySelector<HTMLButtonElement>(
                '[data-test="Viewer Update Button"]',
            )!;
            expect(refresh.textContent).toContain("Update");
            expect(refresh.disabled).toBe(false);
            await act(async () => {
                refresh.click();
            });
            await vi.waitFor(
                () =>
                    expect(container.textContent).toContain(
                        "Two plus three plus four is 9.",
                    ),
                { timeout: 10_000 },
            );
            expect(refresh.disabled).toBe(true);
        } finally {
            await act(async () => root.unmount());
            container.remove();
        }
    });

    it("puts the viewer where viewerLocation says, and hides the formatter when asked", async () => {
        // A store of its own, so this editor's document is not the first's.
        const ownStore = createDoenetStore();
        ownStore.instance.worker = new CellsCoreWorker() as any;
        (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
        const container = document.createElement("div");
        document.body.append(container);
        const root = createRoot(container);
        try {
            await act(async () => {
                root.render(
                    <EditorViewer
                        doenetML={SOURCE}
                        store={ownStore}
                        viewerLocation="top"
                        showFormatter={false}
                    />,
                );
            });
            await vi.waitFor(
                () =>
                    expect(container.textContent).toContain(
                        "Two plus three is 5.",
                    ),
                { timeout: 10_000 },
            );
            const pair = container.querySelector(".resizable-panel-pair")!;
            expect(pair.classList.contains("vertical")).toBe(true);
            const panels = pair.querySelectorAll(".panel-inner");
            expect(panels[0].querySelector(".doenet-viewer")).not.toBeNull();
            expect(panels[1].querySelector("textarea")).not.toBeNull();
            expect(container.textContent).not.toContain("Pretty Print");
        } finally {
            await act(async () => root.unmount());
            container.remove();
        }
    });
});
