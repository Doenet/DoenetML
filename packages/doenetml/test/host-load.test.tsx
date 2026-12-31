// @vitest-environment jsdom
/**
 * What the prototype loads for a host, and what it tells the host of the
 * load: `PageViewer` reloads for a new attempt or locale but not for a new
 * `initialState` alone, as `DoenetViewer` does; and with the real cells
 * worker, `generatedVariantCallback` is called with the variant the load
 * chose, its picks too where the core reports them (the README's host-API
 * table).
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
import { createDoenetStore } from "../src/state/store";
import { defaultFlags } from "../src/DoenetML";
import { dastActions } from "../src/state/redux-slices/dast";
import { PageViewer } from "../src/viewer/page-viewer";
import { ContentCatalogsContext, contentCatalogsOf } from "../src/i18n";
// The cells worker is read from its source, as the worker's own tests do.
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

// This file's documents share one store, as one page's document does.
const store = createDoenetStore();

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
        variant: vi.fn(async () => null),
        diagnostics: vi.fn(async () => []),
        documentStructure: vi.fn(async () => null),
        setCoreType: vi.fn(),
    };
    store.instance.worker = worker as any;
    return worker;
}

describe("the prototype's reloads", () => {
    afterEach(() => {
        store.instance.host = HOST;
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

describe("the catalogs the core is handed", () => {
    it("are the content's, not English's or the chrome's", () => {
        const catalogs = { en: "E", es: "S", ar: "A" };
        expect(contentCatalogsOf("es", catalogs)).toEqual({ es: "S" });
        expect(contentCatalogsOf("es-MX", catalogs)).toEqual({ es: "S" });
        expect(contentCatalogsOf("en", catalogs)).toBeUndefined();
        expect(contentCatalogsOf("fr", catalogs)).toBeUndefined();
        expect(contentCatalogsOf("es", undefined)).toBeUndefined();
    });

    it("go to the core beside the host's, and reload it when they arrive, as DocViewer's", async () => {
        const worker = fakeWorker();
        (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
        const root = createRoot(document.createElement("div"));
        const show = (
            catalogs: Record<string, string> | undefined,
            localeData?: { locale: string; resources: Record<string, string> },
        ) =>
            act(async () => {
                root.render(
                    <Provider store={store}>
                        <ContentCatalogsContext.Provider value={catalogs}>
                            <PageViewer
                                source="<p>a</p>"
                                flags={defaultFlags}
                                darkMode="auto"
                                attempt={{ localeData }}
                                host={HOST}
                            />
                        </ContentCatalogsContext.Provider>
                    </Provider>,
                );
            });
        const settle = () =>
            act(() => new Promise((done) => setTimeout(done, 100)));
        try {
            // A host that names Spanish and passes no catalogs.
            const named = { locale: "es", resources: {} };
            await show(undefined, named);
            await vi.waitFor(() =>
                expect(worker.returnDast).toHaveBeenCalledTimes(1),
            );
            expect(worker.initialize).toHaveBeenLastCalledWith(
                expect.objectContaining({ localeData: named }),
            );
            // Its catalog arrives: the document reloads with it.
            await show({ es: "S" }, named);
            await vi.waitFor(() =>
                expect(worker.returnDast).toHaveBeenCalledTimes(2),
            );
            expect(worker.initialize).toHaveBeenLastCalledWith(
                expect.objectContaining({
                    localeData: { locale: "es", resources: { es: "S" } },
                }),
            );
            // The same catalogs again, in a new object: no reload.
            await show({ es: "S" }, { locale: "es", resources: {} });
            await settle();
            expect(worker.returnDast).toHaveBeenCalledTimes(2);
            // An authored `<document lang>` with no host locale: English
            // for the core to resolve against, with the catalog; a host's
            // own catalogs win over a loaded one.
            await show({ es: "S" }, { locale: "en", resources: { es: "H" } });
            await vi.waitFor(() =>
                expect(worker.returnDast).toHaveBeenCalledTimes(3),
            );
            expect(worker.initialize).toHaveBeenLastCalledWith(
                expect.objectContaining({
                    localeData: { locale: "en", resources: { es: "H" } },
                }),
            );
        } finally {
            await act(async () => root.unmount());
        }
    });
});

describe("the variant a host gets from the cells core", () => {
    afterEach(() => {
        store.instance.host = HOST;
    });

    /** Load `source` through the prototype's own path with the real cells
     * worker, and return the callbacks the host got. */
    async function loadWithCells(
        source: string,
        requestedVariantIndex?: number,
    ) {
        const worker = new CellsCoreWorker();
        store.instance.worker = worker as any;
        const generatedVariantCallback = vi.fn();
        const documentStructureCallback = vi.fn();
        const initializedCallback = vi.fn();
        store.instance.host = {
            ...HOST,
            generatedVariantCallback,
            documentStructureCallback,
            initializedCallback,
        };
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
    it("hands the host the variant's index and name when the core reports no picks", async () => {
        // The cells core does not report what the variant components of
        // these documents picked (ADR 0085), so `generatedVariant()` is
        // `null`; the host still gets the variant the load chose, without
        // its `subvariants`.
        for (const [source, index] of [
            [
                `<section><selectFromSequence name="n" from="1" to="3"/><p>$n</p></section>`,
                2,
            ],
            [`<problem><p>x</p></problem>${SELECT}`, 3],
            [
                `<repeatForSequence length="2"><p>x</p></repeatForSequence>${SELECT}`,
                2,
            ],
        ] as const) {
            const host = await loadWithCells(source, index);
            expect(host.generatedVariantCallback).toHaveBeenCalledTimes(1);
            const reported = host.generatedVariantCallback.mock.calls[0][0];
            expect(reported).toEqual({
                variantInfo: {
                    index,
                    name: ["a", "b", "c"][index - 1],
                },
                allPossibleVariants: ["a", "b", "c"],
                activityId: "act",
                docId: "doc",
            });
            // The structure and the load are still reported.
            expect(host.documentStructureCallback).toHaveBeenCalledTimes(1);
            expect(host.initializedCallback).toHaveBeenCalledTimes(1);
        }
    });
});
