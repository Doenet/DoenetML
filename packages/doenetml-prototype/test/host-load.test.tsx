// @vitest-environment jsdom
/**
 * What the prototype loads for a host, and what it tells the host of the
 * load: `PageViewer` reloads for a new attempt or locale but not for a new
 * `initialState` alone, as `DoenetViewer` does; and with the real cells
 * worker, `generatedVariantCallback` is called only when the core reports
 * the variant it loaded as (the README's host-API table).
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import type { HostSettings } from "../src/host";
import { hostOf, makeStore } from "../src/state/store";
import { workerCache } from "../src/state/redux-slices/core/thunks";
import { _coreReducerActions } from "../src/state/redux-slices/core";
import { defaultFlags } from "../src/DoenetML";
import { dastActions } from "../src/state/redux-slices/dast";
import { PageViewer } from "../src/viewer/page-viewer";
// The cells worker is read from its source, as the worker's own tests do.
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

const store = makeStore();
/** The store's host, as `PageViewer` sets it. */
const setHost = (settings: HostSettings) => hostOf(store).set(settings);

beforeAll(async () => {
    await initCellsCore(
        readFileSync(
            resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
});

const HOST: HostSettings = {
    activityId: "act",
    docId: "doc",
    attemptNumber: 3,
    messageParent: false,
};

/** A worker that loads an empty document, made the store's. */
function fakeWorker() {
    const worker = {
        setSource: vi.fn(async () => {}),
        initialize: vi.fn(async () => {}),
        setStateReporter: vi.fn(),
        setEventSender: vi.fn(),
        setSolutionViewRequester: vi.fn(),
        returnDast: vi.fn(async () => ({
            type: "root",
            children: [],
            elements: [],
            warnings: [],
            errors: [],
        })),
        generatedVariant: vi.fn(async () => null),
        documentStructure: vi.fn(async () => null),
        setCoreType: vi.fn(),
    };
    workerCache.push({ worker: worker as any });
    store.dispatch(
        _coreReducerActions._setWorkerCacheKey(workerCache.length - 1),
    );
    return worker;
}

describe("the prototype's reloads", () => {
    afterEach(() => {
        setHost(HOST);
    });

    it("reloads for a new attempt or locale, but not for a new initialState alone", async () => {
        const worker = fakeWorker();
        (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
        const container = document.createElement("div");
        const root = createRoot(container);
        const show = (attempt: Record<string, unknown>) =>
            act(async () => {
                root.render(
                    <Provider store={store}>
                        <PageViewer
                            source="<p>a</p>"
                            flags={defaultFlags}
                            darkMode="auto"
                            attempt={attempt}
                            host={HOST}
                        />
                    </Provider>,
                );
            });
        // Long enough for a reload the render started to reach the worker.
        const settle = () =>
            act(() => new Promise((done) => setTimeout(done, 100)));
        try {
            await show({ attemptNumber: 1, initialState: { s: 1 } });
            await vi.waitFor(() =>
                expect(worker.returnDast).toHaveBeenCalledTimes(1),
            );
            await show({ attemptNumber: 1, initialState: { s: 2 } });
            await settle();
            expect(worker.initialize).toHaveBeenCalledTimes(1);
            expect(worker.returnDast).toHaveBeenCalledTimes(1);
            await show({ attemptNumber: 2, initialState: { s: 2 } });
            await vi.waitFor(() =>
                expect(worker.returnDast).toHaveBeenCalledTimes(2),
            );
            expect(worker.initialize).toHaveBeenLastCalledWith({
                flags: defaultFlags,
                attemptNumber: 2,
                initialState: { s: 2 },
            });
            // A new locale is a new load too.
            const localeData = { locale: "es", resources: {} };
            await show({
                attemptNumber: 2,
                initialState: { s: 2 },
                localeData,
            });
            await vi.waitFor(() =>
                expect(worker.returnDast).toHaveBeenCalledTimes(3),
            );
            expect(worker.initialize).toHaveBeenLastCalledWith(
                expect.objectContaining({ localeData }),
            );
        } finally {
            await act(async () => root.unmount());
        }
    });
});

describe("the variant a host gets from the cells core", () => {
    afterEach(() => {
        setHost(HOST);
    });

    /** Load `source` through the prototype's own path with the real cells
     * worker, and return the callbacks the host got. */
    async function loadWithCells(
        source: string,
        requestedVariantIndex?: number,
    ) {
        const worker = new CellsCoreWorker();
        workerCache.push({ worker: worker as any });
        store.dispatch(
            _coreReducerActions._setWorkerCacheKey(workerCache.length - 1),
        );
        const generatedVariantCallback = vi.fn();
        const documentStructureCallback = vi.fn();
        const initializedCallback = vi.fn();
        setHost({
            ...HOST,
            generatedVariantCallback,
            documentStructureCallback,
            initializedCallback,
        });
        await store.dispatch(
            dastActions.setSourceAndStartWorker({
                source,
                flags: defaultFlags,
                attempt: {
                    activityId: "act",
                    docId: "doc",
                    requestedVariantIndex,
                },
            }),
        );
        return {
            generatedVariantCallback,
            documentStructureCallback,
            initializedCallback,
        };
    }

    const SELECT = `<selectFromSequence name="n" from="1" to="3"/><p>$n</p>`;

    it("hands the host the variant it asked for", async () => {
        const host = await loadWithCells(SELECT, 2);
        expect(host.generatedVariantCallback).toHaveBeenCalledTimes(1);
        expect(host.generatedVariantCallback.mock.calls[0][0]).toMatchObject({
            variantInfo: { index: 2, name: "b" },
            allPossibleVariants: ["a", "b", "c"],
            activityId: "act",
            docId: "doc",
        });
        expect(host.documentStructureCallback).toHaveBeenCalledTimes(1);
        expect(host.initializedCallback).toHaveBeenCalledTimes(1);
    });

    // The README's `generatedVariantCallback` row.
    it("does not call generatedVariantCallback when the core reports no variant", async () => {
        // A load that names no variant loads the first, as every consumer
        // of the core API does (ADR 0120, drift 3), so it reports one.
        for (const [source, index] of [
            [`<problem><p>x</p></problem>${SELECT}`, 2],
            [
                `<repeatForSequence length="2"><p>x</p></repeatForSequence>${SELECT}`,
                2,
            ],
        ] as const) {
            const host = await loadWithCells(source, index);
            expect(host.generatedVariantCallback).not.toHaveBeenCalled();
            // The structure and the load are still reported.
            expect(host.documentStructureCallback).toHaveBeenCalledTimes(1);
            expect(host.initializedCallback).toHaveBeenCalledTimes(1);
        }
    });
});
