// @vitest-environment jsdom
/**
 * Two documents on one page keep apart: each viewer has a store of its own
 * (`makeStore`), with its own flat DAST, its own worker and its own host,
 * so an action in one changes nothing in the other, and each host hears
 * only of its own document.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { beforeAll, describe, expect, it, vi } from "vitest";
import type { HostSettings } from "../src/host";
import { makeStore, type AppStore } from "../src/state/store";
import { getWorker, workerCache } from "../src/state/redux-slices/core/thunks";
import {
    _coreReducerActions,
    coreActions,
} from "../src/state/redux-slices/core";
import { defaultFlags } from "../src/DoenetML";
import { PageViewer } from "../src/viewer/page-viewer";
// The bridge is not exported from the worker's build; read from source.
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

beforeAll(async () => {
    await initCellsCore(
        readFileSync(
            resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
});

/** A store with a cells worker of its own, in this thread. */
function storeWithWorker() {
    const store = makeStore();
    workerCache.push({ worker: new CellsCoreWorker() as any });
    store.dispatch(
        _coreReducerActions._setWorkerCacheKey(workerCache.length - 1),
    );
    return store;
}

const SOURCE = (word: string) =>
    `<p name="p">Word: <text name="t">${word}</text></p>` +
    `<textInput name="ti" prefill="${word}"/><p name="echo">$ti</p>`;

describe("two documents on one page", () => {
    it("each keeps its own DAST, worker, actions and host", async () => {
        (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
        const stores = [storeWithWorker(), storeWithWorker()];
        const hosts: HostSettings[] = ["one", "two"].map((docId) => ({
            activityId: "act",
            docId,
            attemptNumber: 1,
            messageParent: false,
            initializedCallback: vi.fn(),
        }));
        const containers = stores.map(() => document.createElement("div"));
        containers.forEach((c) => document.body.append(c));
        const roots = containers.map((c) => createRoot(c));
        const show = (store: AppStore, i: number, word: string) =>
            roots[i].render(
                <Provider store={store}>
                    <PageViewer
                        source={SOURCE(word)}
                        flags={defaultFlags}
                        darkMode="light"
                        host={hosts[i]}
                    />
                </Provider>,
            );
        try {
            await act(async () => {
                show(stores[0], 0, "apple");
                show(stores[1], 1, "pear");
            });
            await vi.waitFor(
                () => {
                    expect(containers[0].textContent).toContain("Word: apple");
                    expect(containers[1].textContent).toContain("Word: pear");
                },
                { timeout: 10_000 },
            );
            expect(containers[0].textContent).not.toContain("pear");
            expect(containers[1].textContent).not.toContain("apple");

            // Each store has its worker.
            const [w0, w1] = stores.map((s) => getWorker(s.getState()));
            expect(w0).toBeDefined();
            expect(w0).not.toBe(w1);

            // Each host heard of its own document only.
            await vi.waitFor(() => {
                expect(hosts[0].initializedCallback).toHaveBeenCalledWith({
                    activityId: "act",
                    docId: "one",
                });
                expect(hosts[1].initializedCallback).toHaveBeenCalledWith({
                    activityId: "act",
                    docId: "two",
                });
            });
            expect(hosts[0].initializedCallback).toHaveBeenCalledTimes(1);
            expect(hosts[1].initializedCallback).toHaveBeenCalledTimes(1);

            // An action in the first document changes the first only.
            const elements = stores[0].getState().dast.flatDastRoot.elements;
            const ti = elements.findIndex(
                (e: any) => e?.type === "element" && e.name === "textInput",
            );
            expect(ti).toBeGreaterThan(0);
            for (const actionName of ["updateImmediateValue", "updateValue"]) {
                await act(async () => {
                    await stores[0].dispatch(
                        coreActions.dispatchAction({
                            component: "textInput",
                            componentIdx: ti,
                            actionName,
                            args: { text: "plum" },
                        }),
                    );
                });
            }
            await vi.waitFor(() =>
                expect(
                    containers[0].querySelector("#echo")?.textContent,
                ).toContain("plum"),
            );
            expect(containers[1].querySelector("#echo")?.textContent).toContain(
                "pear",
            );
            expect(containers[1].textContent).not.toContain("plum");
        } finally {
            await act(async () => roots.forEach((r) => r.unmount()));
            containers.forEach((c) => c.remove());
        }
    });
});
