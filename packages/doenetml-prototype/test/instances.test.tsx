// @vitest-environment jsdom
/**
 * Two documents on one page share nothing (#3967): each `DoenetML` has its
 * own store, its own host settings and its own core worker, so each shows
 * its own document, its worker's reports reach its own host's callbacks,
 * and unmounting one ends its worker alone.
 *
 * The page's `Worker` is replaced by one that runs the cells core on this
 * thread, behind a `MessageChannel`, so `DoenetML` starts it as it would
 * the real `cells-worker.js`.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import * as Comlink from "comlink";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { DoenetML } from "../src/DoenetML";
import { doenetGlobalConfig } from "../src/global-config";
import { createDoenetStore } from "../src/state/store";
import { coreThunks } from "../src/state/redux-slices/core/thunks";
import type { HostSettings } from "../src/host";
// The cells worker is read from its source, as the worker's own tests do.
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

/** A `Worker` running the cells core on this thread. */
class InProcessWorker {
    static started: InProcessWorker[] = [];
    terminated = false;
    private port: MessagePort;
    constructor() {
        const { port1, port2 } = new MessageChannel();
        Comlink.expose(new CellsCoreWorker(), port2);
        this.port = port1;
        InProcessWorker.started.push(this);
    }
    postMessage(message: unknown, transfer?: Transferable[]) {
        this.port.postMessage(message, transfer ?? []);
    }
    addEventListener(type: string, listener: any) {
        this.port.addEventListener(type, listener);
        this.port.start();
    }
    removeEventListener(type: string, listener: any) {
        this.port.removeEventListener(type, listener);
    }
    terminate() {
        this.terminated = true;
        this.port.close();
    }
}

const originalWorker = globalThis.Worker;
const originalUrl = doenetGlobalConfig.doenetCellsWorkerUrl;

beforeAll(async () => {
    await initCellsCore(
        readFileSync(
            resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
    (globalThis as any).Worker = InProcessWorker;
    doenetGlobalConfig.doenetCellsWorkerUrl = "cells-worker.js";
    (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
});

afterAll(() => {
    (globalThis as any).Worker = originalWorker;
    doenetGlobalConfig.doenetCellsWorkerUrl = originalUrl;
});

describe("two documents on one page", () => {
    it("each DoenetML shows its own document and calls its own host", async () => {
        const first = { initializedCallback: vi.fn() };
        const second = { initializedCallback: vi.fn() };
        const containers = [
            document.createElement("div"),
            document.createElement("div"),
        ];
        const roots = containers.map((c) => createRoot(c));
        await act(async () => {
            roots[0].render(
                <DoenetML
                    doenetML="<p>first document</p>"
                    activityId="act"
                    docId="one"
                    initializedCallback={first.initializedCallback}
                />,
            );
            roots[1].render(
                <DoenetML
                    doenetML="<p>second document</p>"
                    activityId="act"
                    docId="two"
                    initializedCallback={second.initializedCallback}
                />,
            );
        });
        try {
            await vi.waitFor(
                () => {
                    expect(containers[0].textContent).toContain(
                        "first document",
                    );
                    expect(containers[1].textContent).toContain(
                        "second document",
                    );
                },
                { timeout: 10000 },
            );
            expect(containers[0].textContent).not.toContain("second");
            expect(containers[1].textContent).not.toContain("first");
            expect(first.initializedCallback.mock.calls).toEqual([
                [{ activityId: "act", docId: "one" }],
            ]);
            expect(second.initializedCallback.mock.calls).toEqual([
                [{ activityId: "act", docId: "two" }],
            ]);

            // A worker each, and unmounting one ends its worker alone.
            const workers = InProcessWorker.started.slice(-2);
            expect(workers).toHaveLength(2);
            await act(async () => roots[0].unmount());
            expect(workers.map((w) => w.terminated)).toEqual([true, false]);
        } finally {
            await act(async () => roots[1].unmount());
        }
        expect(InProcessWorker.started.every((w) => w.terminated)).toBe(true);
    });

    it("two stores report to their own hosts", async () => {
        const host = (docId: string): HostSettings => ({
            activityId: "act",
            docId,
            attemptNumber: 1,
            messageParent: false,
            reportScoreAndStateCallback: vi.fn(),
            setIsInErrorState: vi.fn(),
        });
        const stores = [
            createDoenetStore({ host: host("one") }),
            createDoenetStore({ host: host("two") }),
        ];
        const reporters: ((report: unknown) => void)[] = [];
        stores.forEach((store, i) => {
            store.instance.worker = {
                initialize: vi.fn(async () => {}),
                setStateReporter: vi.fn(async (r: any) => {
                    reporters[i] = r;
                }),
                setEventSender: vi.fn(),
                setSolutionViewRequester: vi.fn(),
                returnDast: vi.fn(async () => {
                    if (i === 1) throw Error("no load");
                    return {
                        type: "root",
                        children: [],
                        elements: [],
                        warnings: [],
                        errors: [],
                    };
                }),
                generatedVariant: vi.fn(async () => null),
                documentStructure: vi.fn(async () => null),
            } as any;
        });
        vi.spyOn(console, "warn").mockImplementation(() => {});
        for (const store of stores) {
            await store.dispatch(coreThunks.retrieveDast());
        }

        // The second document failed to load; the first did not.
        expect(stores.map((s) => s.getState().core.inErrorState)).toEqual([
            false,
            true,
        ]);
        expect(stores[0].instance.host.setIsInErrorState).not.toBeCalled();
        expect(stores[1].instance.host.setIsInErrorState).toBeCalledWith(true);

        reporters[0]({ score: 1, state: "first" });
        reporters[1]({ score: 0, state: "second" });
        expect(
            (stores[0].instance.host.reportScoreAndStateCallback as any).mock
                .calls,
        ).toEqual([
            [{ score: 1, state: "first", activityId: "act", docId: "one" }],
        ]);
        expect(
            (stores[1].instance.host.reportScoreAndStateCallback as any).mock
                .calls,
        ).toEqual([
            [{ score: 0, state: "second", activityId: "act", docId: "two" }],
        ]);
    });
});

describe("what the editor's viewer is handed", () => {
    /** Show `doenetML` in a `DoenetML` with `props`, until it has loaded. */
    async function show(doenetML: string, props: Record<string, unknown>) {
        const container = document.createElement("div");
        const root = createRoot(container);
        const initializedCallback = vi.fn();
        await act(async () => {
            root.render(
                <DoenetML
                    doenetML={doenetML}
                    requestedVariantIndex={1}
                    initializedCallback={initializedCallback}
                    {...props}
                />,
            );
        });
        await vi.waitFor(() => expect(initializedCallback).toHaveBeenCalled(), {
            timeout: 10000,
        });
        return { container, unmount: () => act(async () => root.unmount()) };
    }

    it("hands the host each load's diagnostics, with their positions, and [] for none", async () => {
        const setDiagnosticsCallback = vi.fn();
        const source = `<p>a</p>\n<notAComponent />`;
        const shown = await show(source, { setDiagnosticsCallback });
        try {
            expect(setDiagnosticsCallback).toHaveBeenCalledTimes(1);
            const [diagnostics, given] = setDiagnosticsCallback.mock.calls[0];
            expect(given).toBe(source);
            const found = diagnostics.find((d: any) =>
                /notAComponent/.test(d.message),
            );
            expect(found).toMatchObject({
                type: "error",
                position: {
                    start: { line: 2, column: expect.any(Number) },
                    end: { line: 2 },
                },
            });
            expect(found.position.start.offset).toBeGreaterThanOrEqual(9);
        } finally {
            await shown.unmount();
        }

        const clean = vi.fn();
        const cleanShown = await show("<p>clean</p>", {
            setDiagnosticsCallback: clean,
        });
        try {
            expect(clean.mock.calls).toEqual([[[], "<p>clean</p>"]]);
        } finally {
            await cleanShown.unmount();
        }
    });

    it("calls onInit with the document's root element", async () => {
        const onInit = vi.fn();
        const shown = await show("<p>root</p>", { onInit });
        try {
            expect(onInit).toHaveBeenCalledTimes(1);
            const element = onInit.mock.calls[0][0] as HTMLElement;
            expect(element.classList.contains("doenet-document")).toBe(true);
            expect(shown.container.contains(element)).toBe(true);
        } finally {
            await shown.unmount();
        }
    });
});
