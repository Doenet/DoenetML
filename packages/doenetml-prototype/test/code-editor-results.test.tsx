// @vitest-environment jsdom
/**
 * A code editor with `showResults` draws its committed value beside it as
 * a document of its own, as the current viewer's `EditorViewer` does: its
 * own store and worker, its ids after the editor's (`<id>::`), and a new
 * value redrawn there once the editor commits it.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import * as Comlink from "comlink";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { makeStore } from "../src/state/store";
import { workerCache } from "../src/state/redux-slices/core/thunks";
import {
    _coreReducerActions,
    coreActions,
} from "../src/state/redux-slices/core";
import { doenetGlobalConfig } from "../src/global-config";
import { defaultFlags } from "../src/DoenetML";
import { PageViewer } from "../src/viewer/page-viewer";
// The bridge is not exported from the worker's build; read from source.
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

// The editor itself is not what is tested: a plain text area stands in.
vi.mock("@doenet/codemirror", () => ({
    CodeMirror: ({ value }: { value: string }) => (
        <textarea readOnly value={value} />
    ),
}));

/** Each `Worker` the viewer makes is a cells worker in this thread, behind
 * Comlink as in a browser. */
class InThreadWorker {
    constructor() {
        const { port1, port2 } = new MessageChannel();
        Comlink.expose(new CellsCoreWorker(), port2 as any);
        return port1 as any;
    }
}

beforeAll(async () => {
    await initCellsCore(
        readFileSync(
            resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
    vi.stubGlobal("Worker", InThreadWorker);
    doenetGlobalConfig.doenetCellsWorkerUrl = "http://localhost/cells.js";
});

describe("a code editor's results", () => {
    it("are its committed value, drawn as a document of its own", async () => {
        (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
        const store = makeStore();
        workerCache.push({ worker: new CellsCoreWorker() as any });
        store.dispatch(
            _coreReducerActions._setWorkerCacheKey(workerCache.length - 1),
        );
        // Drawn as in a browser, where the results are drawn.
        const getState = store.getState.bind(store);
        vi.spyOn(store, "getState").mockImplementation(() => {
            const state = getState();
            return {
                ...state,
                global: { ...state.global, renderingOnServer: false },
            };
        });
        const container = document.createElement("div");
        document.body.append(container);
        const root = createRoot(container);
        try {
            await act(async () =>
                root.render(
                    <Provider store={store}>
                        <PageViewer
                            source={
                                `<p name="q">outside</p>` +
                                `<codeEditor name="ce" showResults resultsLocation="end" ` +
                                `prefill="&lt;p name='q'>inside&lt;/p>"/>`
                            }
                            flags={defaultFlags}
                            darkMode="light"
                            host={{
                                activityId: "a",
                                docId: "1",
                                attemptNumber: 1,
                                messageParent: false,
                            }}
                        />
                    </Provider>,
                ),
            );
            await vi.waitFor(
                () =>
                    expect(
                        container.querySelector(".code-editor-results")
                            ?.textContent,
                    ).toContain("inside"),
                { timeout: 15_000 },
            );
            const editor = container.querySelector(".code-editor")!;
            expect(editor.className).toContain("code-editor-end");
            expect(editor.id).toBe("ce");
            // The results' ids follow the editor's, so they do not repeat
            // the page's.
            const results = editor.querySelector(".code-editor-results")!;
            expect(results.querySelector(`[id="${editor.id}::q"]`)).not.toBe(
                null,
            );
            expect(container.querySelector("#q")?.textContent).toBe("outside");
            // The results run on a worker of their own.
            expect(workerCache.length).toBeGreaterThanOrEqual(2);

            // A committed edit is drawn there.
            const elements = store.getState().dast.flatDastRoot.elements;
            const ce = elements.findIndex(
                (e: any) => e?.type === "element" && e.name === "codeEditor",
            );
            for (const actionName of ["updateImmediateValue", "updateValue"]) {
                await act(async () => {
                    await store.dispatch(
                        coreActions.dispatchAction({
                            component: "codeEditor",
                            componentIdx: ce,
                            actionName,
                            args: { text: "<p name='q'>changed</p>" },
                        }),
                    );
                });
            }
            await vi.waitFor(
                () => expect(results.textContent).toContain("changed"),
                { timeout: 15_000 },
            );
        } finally {
            await act(async () => root.unmount());
            container.remove();
        }
    }, 40_000);
});
