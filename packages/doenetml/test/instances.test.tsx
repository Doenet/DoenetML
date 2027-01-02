// @vitest-environment jsdom
/**
 * Two documents on one page share nothing (#3967): each `DoenetML` has its
 * own store, its own host settings and its own core worker, so each shows
 * its own document, its worker's reports reach its own host's callbacks,
 * and unmounting one ends its worker alone.
 *
 * The page's `Worker` is replaced by one that runs the cells core on this
 * thread, behind a `MessageChannel`, so `DoenetML` starts it as it would
 * the real `index.js`.
 */
// Render as in a browser, so inputs are fields (`renderingOnServer`).
vi.hoisted(() => {
    process.env.browser = "true";
});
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
import {
    GRACEFUL_TERMINATE_TIMEOUT_MS,
    terminateWorker,
} from "../src/state/instance";
import { coreThunks } from "../src/state/redux-slices/core/thunks";
import { sharedCoreWorkerStats } from "../src/state/core-worker-pool";
import type { HostSettings } from "../src/host";
// The cells worker is read from its source, as the worker's own tests do.
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import {
    CellsCoreWorker,
    STATE_REPORT_DELAY_MS,
} from "../../doenetml-worker/src/cells/worker";

/** A `Worker` running the cells core on this thread. */
class InProcessWorker {
    static started: InProcessWorker[] = [];
    terminated = false;
    private port: MessagePort;
    private core = new CellsCoreWorker();
    constructor() {
        const { port1, port2 } = new MessageChannel();
        Comlink.expose(this.core, port2);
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
    /** As a killed thread: its pending report never goes out. */
    terminate() {
        this.terminated = true;
        this.core._cancelReport();
        this.core._reporter = undefined;
        this.port.close();
    }
}

const originalWorker = globalThis.Worker;
const originalClose = (globalThis as any).close;
const originalUrl = doenetGlobalConfig.doenetCellsWorkerUrl;

beforeAll(async () => {
    await initCellsCore(
        readFileSync(
            resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
    (globalThis as any).Worker = InProcessWorker;
    // The worker's own `terminate` ends with `close()`, which here would
    // close the test's window.
    (globalThis as any).close = () => {};
    doenetGlobalConfig.doenetCellsWorkerUrl = "index.js";
    (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
});

afterAll(() => {
    (globalThis as any).Worker = originalWorker;
    (globalThis as any).close = originalClose;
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
            await vi.waitFor(() =>
                expect(workers.map((w) => w.terminated)).toEqual([true, false]),
            );
        } finally {
            await act(async () => roots[1].unmount());
        }
        await vi.waitFor(() =>
            expect(InProcessWorker.started.every((w) => w.terminated)).toBe(
                true,
            ),
        );
    });

    it("hands its host the state not yet reported when it unmounts", async () => {
        const reportScoreAndStateCallback = vi.fn();
        const initializedCallback = vi.fn();
        const container = document.createElement("div");
        document.body.appendChild(container);
        const root = createRoot(container);
        await act(async () => {
            root.render(
                <DoenetML
                    doenetML={`<textInput name="t" /><p>Typed: $t</p>`}
                    activityId="act"
                    docId="saved"
                    initializedCallback={initializedCallback}
                    reportScoreAndStateCallback={reportScoreAndStateCallback}
                />,
            );
        });
        let unmounted = false;
        try {
            await vi.waitFor(
                () => expect(initializedCallback).toHaveBeenCalled(),
                { timeout: 10000 },
            );
            const worker = InProcessWorker.started.at(-1)!;
            await vi.waitFor(
                () => expect(container.querySelector("input")).not.toBeNull(),
                { timeout: 10000 },
            );
            const input = container.querySelector("input")!;
            await act(async () => {
                const setValue = Object.getOwnPropertyDescriptor(
                    Object.getPrototypeOf(input),
                    "value",
                )!.set!;
                setValue.call(input, "kept");
                input.dispatchEvent(new Event("input", { bubbles: true }));
            });
            await act(async () => {
                input.dispatchEvent(
                    new FocusEvent("focusout", { bubbles: true }),
                );
            });
            // The core has the change; its report waits
            // `STATE_REPORT_DELAY_MS`, and the document goes before it.
            await vi.waitFor(() =>
                expect(container.textContent).toContain("Typed: kept"),
            );
            const before = reportScoreAndStateCallback.mock.calls.length;
            await act(async () => root.unmount());
            unmounted = true;
            await vi.waitFor(() => expect(worker.terminated).toBe(true), {
                timeout: STATE_REPORT_DELAY_MS / 2,
            });
            const after = reportScoreAndStateCallback.mock.calls.slice(before);
            expect(after).toHaveLength(1);
            expect(after[0][0]).toMatchObject({
                activityId: "act",
                docId: "saved",
            });
            expect(JSON.stringify(after[0][0].state)).toContain("kept");
        } finally {
            if (!unmounted) await act(async () => root.unmount());
            container.remove();
        }
    });

    it("moving to another attempt hands over the last one's state, to its own host, and other flags keep the work on screen", async () => {
        const reports: { attempt: number; docId: string; state: string }[] = [];
        const container = document.createElement("div");
        document.body.appendChild(container);
        const root = createRoot(container);
        const show = (attempt: number, flags = {}) =>
            act(async () =>
                root.render(
                    <DoenetML
                        doenetML={`<textInput name="t" /><p>Typed: $t</p>`}
                        activityId="act"
                        docId={`doc${attempt}`}
                        attemptNumber={attempt}
                        flags={flags}
                        reportScoreAndStateCallback={({ docId, state }) =>
                            reports.push({
                                attempt,
                                docId,
                                state: JSON.stringify(state),
                            })
                        }
                    />,
                ),
            );
        const shows = (text: string) =>
            vi.waitFor(() => expect(container.textContent).toContain(text), {
                timeout: 10000,
            });
        const type = async (text: string) => {
            const input = container.querySelector("input")!;
            await act(async () => {
                Object.getOwnPropertyDescriptor(
                    Object.getPrototypeOf(input),
                    "value",
                )!.set!.call(input, text);
                input.dispatchEvent(new Event("input", { bubbles: true }));
            });
            await act(async () => {
                input.dispatchEvent(
                    new FocusEvent("focusout", { bubbles: true }),
                );
            });
            await shows(`Typed: ${text}`);
            // The page has its mirror; the host's report waits.
            await act(() => new Promise((done) => setTimeout(done, 100)));
        };
        try {
            await show(1);
            await vi.waitFor(
                () => expect(container.querySelector("input")).not.toBeNull(),
                { timeout: 10000 },
            );
            await vi.waitFor(() => expect(reports).toHaveLength(1));
            await type("kept");
            expect(reports).toHaveLength(1);

            // Read-only now: the work stays, and is handed over.
            await show(1, { readOnly: true });
            await vi.waitFor(
                () =>
                    expect(container.querySelector("input")!.disabled).toBe(
                        true,
                    ),
                { timeout: 10000 },
            );
            await shows("Typed: kept");
            expect(reports).toHaveLength(2);
            expect(reports[1]).toMatchObject({ attempt: 1, docId: "doc1" });
            expect(reports[1].state).toContain("kept");

            await show(1);
            await vi.waitFor(
                () =>
                    expect(container.querySelector("input")!.disabled).toBe(
                        false,
                    ),
                { timeout: 10000 },
            );
            await type("more");
            await show(2);
            await vi.waitFor(
                () => expect(container.textContent).not.toContain("more"),
                { timeout: 10000 },
            );
            await vi.waitFor(() =>
                expect(reports.at(-1)).toMatchObject({ attempt: 2 }),
            );
            const more = reports.filter((r) => r.state.includes("more"));
            expect(more).toHaveLength(1);
            expect(more[0]).toMatchObject({ attempt: 1, docId: "doc1" });
        } finally {
            await act(async () => root.unmount());
            container.remove();
        }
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

/** Render each source in a `DoenetML` of its own, until all have loaded. */
async function showAll(sources: string[]) {
    const containers = sources.map(() => document.createElement("div"));
    const roots = containers.map((c) => createRoot(c));
    const loaded = sources.map(() => vi.fn());
    await act(async () => {
        sources.forEach((source, i) =>
            roots[i].render(
                <DoenetML doenetML={source} initializedCallback={loaded[i]} />,
            ),
        );
    });
    await vi.waitFor(
        () => loaded.forEach((cb) => expect(cb).toHaveBeenCalled()),
        { timeout: 10000 },
    );
    return { containers, roots };
}

describe("documents sharing a worker (#1466)", () => {
    const config = (globalThis as any).doenetGlobalConfig;
    afterAll(() => {
        delete config.useSharedCoreWorker;
        delete config.sharedCoreWorkerMaxCores;
        delete config.createExternalCoreWorkerPort;
    });

    it("with useSharedCoreWorker, documents share a worker, up to its cap", async () => {
        config.useSharedCoreWorker = true;
        config.sharedCoreWorkerMaxCores = 2;
        const before = InProcessWorker.started.length;
        const { containers, roots } = await showAll([
            "<p>first shared</p>",
            "<p>second shared</p>",
            "<p>third shared</p>",
        ]);
        try {
            expect(containers.map((c) => c.textContent)).toEqual([
                "first shared",
                "second shared",
                "third shared",
            ]);
            // Two cores on the first worker, the third on another.
            expect(InProcessWorker.started.length - before).toBe(2);
            expect(sharedCoreWorkerStats()).toEqual({
                hosts: 2,
                liveCores: 3,
            });
            // A document's unmount ends its core, not the worker.
            await act(async () => roots[0].unmount());
            await vi.waitFor(() =>
                expect(sharedCoreWorkerStats().liveCores).toBe(2),
            );
            expect(
                InProcessWorker.started.slice(before).map((w) => w.terminated),
            ).toEqual([false, false]);
        } finally {
            await act(async () => {
                roots[1].unmount();
                roots[2].unmount();
            });
            delete config.useSharedCoreWorker;
        }
        await vi.waitFor(() =>
            expect(sharedCoreWorkerStats().liveCores).toBe(0),
        );
    });

    it("a hung handshake on a shared worker ends it as wedged, and the retry starts on a fresh one", async () => {
        config.useSharedCoreWorker = true;
        config.coreBootMaxAttempts = 2;
        config.coreHandshakeWatchdogMs = 50;
        // The first core's first call hangs, as on a wedged worker. The
        // retry gets a budget a busy runner can't spend.
        const setSource = CellsCoreWorker.prototype.setSource;
        const hang = vi
            .spyOn(CellsCoreWorker.prototype, "setSource")
            .mockImplementationOnce((() => {
                config.coreHandshakeWatchdogMs = 60_000;
                return new Promise(() => {});
            }) as any)
            .mockImplementation(function (this: CellsCoreWorker, ...args) {
                return setSource.apply(this, args);
            });
        // Which host each core is made on.
        const hosts: unknown[] = [];
        const createCore = CellsCoreWorker.prototype.createCore;
        const spy = vi
            .spyOn(CellsCoreWorker.prototype, "createCore")
            .mockImplementation(function (this: CellsCoreWorker, ...args) {
                hosts.push(this);
                return createCore.apply(this, args);
            });
        const hostOf = (core: unknown) =>
            InProcessWorker.started.find((w) => (w as any).core === core);
        let roots: ReturnType<typeof createRoot>[] = [];
        try {
            const shown = await showAll(["<p>after a hang</p>"]);
            roots = shown.roots;
            expect(shown.containers[0].textContent).toBe("after a hang");
            // The hung core's host took no more cores and is ended; the
            // retry's core is on another, still running.
            expect(hosts.length).toBe(2);
            expect(hosts[1] === hosts[0], "the retry's on the same host").toBe(
                false,
            );
            expect(hostOf(hosts[0])?.terminated).toBe(true);
            expect(hostOf(hosts[1])?.terminated).toBe(false);
            expect(sharedCoreWorkerStats().liveCores).toBe(1);
        } finally {
            await act(async () => roots.forEach((r) => r.unmount()));
            delete config.useSharedCoreWorker;
            delete config.coreBootMaxAttempts;
            delete config.coreHandshakeWatchdogMs;
            spy.mockRestore();
            hang.mockRestore();
        }
        await vi.waitFor(() =>
            expect(sharedCoreWorkerStats().liveCores).toBe(0),
        );
    });

    it("takes the host's core port first, and hands it back at unmount", async () => {
        // The host's side: a worker of its own that hosts the cores.
        const host = Comlink.wrap<CellsCoreWorker>(
            new InProcessWorker() as any,
        );
        const destroyed: (boolean | undefined)[] = [];
        config.createExternalCoreWorkerPort = () => {
            const { port1, port2 } = new MessageChannel();
            host.createCore(Comlink.transfer(port2, [port2]));
            return {
                port: port1,
                destroy: (suspectWedge?: boolean) =>
                    destroyed.push(suspectWedge),
            };
        };
        const before = InProcessWorker.started.length;
        const { containers, roots } = await showAll(["<p>hosted</p>"]);
        try {
            expect(containers[0].textContent).toBe("hosted");
            expect(InProcessWorker.started.length).toBe(before);
        } finally {
            await act(async () => roots[0].unmount());
            delete config.createExternalCoreWorkerPort;
        }
        await vi.waitFor(() => expect(destroyed).toEqual([false]));
    });
});

describe("a document not rendering (#2918)", () => {
    it("renders a source edited while it was not rendering", async () => {
        // Ported from noRenderCoreWorker's case: `render={false}` draws
        // nothing but still loads, and a source changed meanwhile is the
        // one drawn once `render` turns true.
        const container = document.createElement("div");
        const root = createRoot(container);
        const loaded = vi.fn();
        const show = (doenetML: string, render: boolean) =>
            act(async () =>
                root.render(
                    <DoenetML
                        doenetML={doenetML}
                        render={render}
                        initializedCallback={loaded}
                    />,
                ),
            );
        try {
            await show("<p>first source</p>", false);
            await vi.waitFor(() => expect(loaded).toHaveBeenCalled(), {
                timeout: 10000,
            });
            expect(container.textContent).not.toContain("first source");
            await show("<p>edited source</p>", false);
            await vi.waitFor(() => expect(loaded).toHaveBeenCalledTimes(2), {
                timeout: 10000,
            });
            expect(container.textContent).not.toContain("source");
            await show("<p>edited source</p>", true);
            await vi.waitFor(() =>
                expect(container.textContent).toContain("edited source"),
            );
            expect(container.textContent).not.toContain("first source");
        } finally {
            await act(async () => root.unmount());
        }
    });
});

describe("ending a document's worker", () => {
    it("ends the thread of a worker whose own terminate never answers", async () => {
        vi.useFakeTimers();
        try {
            const store = createDoenetStore();
            const kill = vi.fn();
            const worker = { terminate: vi.fn(() => new Promise(() => {})) };
            store.instance.worker = worker as any;
            store.instance.terminate = kill;
            const generation = store.instance.loadGeneration;
            const ended = terminateWorker(store.instance);
            // Gone at once, so nothing more is asked of it, and any load
            // still running is overtaken.
            expect(store.instance.worker).toBeUndefined();
            expect(store.instance.loadGeneration).toBe(generation + 1);
            expect(worker.terminate).toHaveBeenCalledTimes(1);
            await vi.advanceTimersByTimeAsync(
                GRACEFUL_TERMINATE_TIMEOUT_MS - 1,
            );
            expect(kill).not.toHaveBeenCalled();
            await vi.advanceTimersByTimeAsync(1);
            await ended;
            // A worker shared with other documents takes no more cores.
            expect(kill.mock.calls).toEqual([[true]]);
        } finally {
            vi.useRealTimers();
        }
    });

    it("under StrictMode, ends the worker of the first mount and loads again in a new one", async () => {
        // React's development remount runs the store's cleanup, which ends
        // the worker, and then mounts the same store again.
        const before = InProcessWorker.started.length;
        const initializedCallback = vi.fn();
        const coreStartFailedCallback = vi.fn();
        const container = document.createElement("div");
        const root = createRoot(container);
        await act(async () => {
            root.render(
                <React.StrictMode>
                    <DoenetML
                        doenetML="<p>strict document</p>"
                        initializedCallback={initializedCallback}
                        coreStartFailedCallback={coreStartFailedCallback}
                    />
                </React.StrictMode>,
            );
        });
        try {
            await vi.waitFor(
                () => expect(initializedCallback).toHaveBeenCalled(),
                { timeout: 10000 },
            );
            expect(container.textContent).toContain("strict document");
            const workers = InProcessWorker.started.slice(before);
            expect(workers.map((w) => w.terminated)).toEqual([true, false]);
            expect(initializedCallback).toHaveBeenCalledTimes(1);
            expect(coreStartFailedCallback).not.toHaveBeenCalled();
        } finally {
            await act(async () => root.unmount());
        }
        await vi.waitFor(() =>
            expect(
                InProcessWorker.started.slice(before).map((w) => w.terminated),
            ).toEqual([true, true]),
        );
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

    it("takes the theme the editor resolved, on its frame", async () => {
        for (const darkMode of ["dark", "light"] as const) {
            const shown = await show("<p>theme</p>", { darkMode });
            try {
                expect(
                    shown.container
                        .querySelector("[data-theme]:has(> .doenet-viewer)")
                        ?.getAttribute("data-theme"),
                ).toBe(darkMode);
            } finally {
                await shown.unmount();
            }
        }
    });
});
