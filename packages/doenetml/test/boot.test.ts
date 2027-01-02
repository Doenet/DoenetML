// @vitest-environment jsdom
/**
 * The worker's handshake is time-boxed and retried, as `DocViewer`'s is
 * (`src/state/boot.ts`): a handshake that hangs is ended and tried again with
 * a fresh worker, and a load whose every handshake hangs fails, telling the
 * host once (`coreStartFailedCallback`) and showing why. The page-wide
 * `doenetGlobalConfig` keys `DocViewer` reads tune it, its test seam too.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { defaultFlags } from "../src/DoenetML";
import { dastActions } from "../src/state/redux-slices/dast";
import { selfSelector as coreSelector } from "../src/state/redux-slices/core";
import {
    CORE_START_FAILED_MESSAGE,
    DEFAULT_CORE_HANDSHAKE_WATCHDOG_MS,
    DOWNLOAD_LIMIT_MS,
    handshakeBudgetMs,
    maxBootAttempts,
    SLOW_DOWNLOAD_NOTICE_MS,
} from "../src/state/boot";
import { missingFileMessage } from "../src/viewer/page-viewer";

// The math engine as it is, and failing where a test says so.
const mathEngine = vi.hoisted(() => ({
    init: undefined as unknown as ReturnType<typeof vi.fn>,
}));
vi.mock(import("@doenet/doenetml-editor/viewer-utils.js"), async (original) => {
    const actual = await original();
    mathEngine.init = vi.fn(actual.initMathEngine);
    return { ...actual, initMathEngine: mathEngine.init as any };
});

const config = (window as any).doenetGlobalConfig;

/** A handshake budget for one that must not time out: on a busy runner a
 * good handshake can take longer than the 50 ms a hung one is given. */
const SLOW_RUNNER_BUDGET_MS = 60_000;

/** A worker that loads an empty document. */
function fakeWorker(overrides: Record<string, unknown> = {}) {
    return {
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
        ...overrides,
    };
}

/** A store whose document has `worker`, and a host that records failures. */
function storeWith(worker: unknown) {
    const store = createDoenetStore();
    const failed = vi.fn();
    const terminate = vi.fn();
    store.instance.host = {
        activityId: "act",
        docId: "doc",
        attemptNumber: 1,
        messageParent: false,
        coreStartFailedCallback: failed,
    };
    store.instance.worker = worker as any;
    store.instance.terminate = terminate;
    return { store, failed, terminate };
}

function load(store: ReturnType<typeof createDoenetStore>) {
    return store.dispatch(
        dastActions.setSourceAndStartWorker({
            source: "<p>a</p>",
            flags: defaultFlags,
        }) as any,
    );
}

describe("the worker's handshake", () => {
    afterEach(() => {
        delete config.coreBootMaxAttempts;
        delete config.coreHandshakeWatchdogMs;
        delete config.__doenetTestCoreInitHook;
    });

    it("reads the host's attempts and budget, and has DocViewer's defaults", () => {
        expect(maxBootAttempts()).toBe(3);
        expect(handshakeBudgetMs()).toBe(DEFAULT_CORE_HANDSHAKE_WATCHDOG_MS);
        config.coreBootMaxAttempts = 1;
        config.coreHandshakeWatchdogMs = 500;
        expect(maxBootAttempts()).toBe(1);
        expect(handshakeBudgetMs()).toBe(500);
        config.coreBootMaxAttempts = "lots";
        config.coreHandshakeWatchdogMs = -1;
        expect(maxBootAttempts()).toBe(3);
        expect(handshakeBudgetMs()).toBe(DEFAULT_CORE_HANDSHAKE_WATCHDOG_MS);
    });

    it("fails a load whose handshake hangs, ends the worker, and tells the host once", async () => {
        config.coreBootMaxAttempts = 1;
        config.coreHandshakeWatchdogMs = 50;
        const phases: string[] = [];
        config.__doenetTestCoreInitHook = (phase: string) => {
            phases.push(phase);
            return phase === "handshake" ? new Promise(() => {}) : undefined;
        };
        const worker = fakeWorker();
        const { store, failed, terminate } = storeWith(worker);

        await load(store);

        expect(failed).toHaveBeenCalledTimes(1);
        expect(failed).toHaveBeenCalledWith({
            activityId: "act",
            docId: "doc",
        });
        expect(terminate).toHaveBeenCalledTimes(1);
        // As wedged: a worker shared with other documents takes no more
        // cores, so a retry doesn't land on it.
        expect(terminate).toHaveBeenCalledWith(true);
        expect(store.instance.worker).toBeUndefined();
        expect(phases).toEqual(["stateLoad", "handshake"]);
        expect(worker.setSource).not.toHaveBeenCalled();
        expect(worker.returnDast).not.toHaveBeenCalled();
        const core = coreSelector(store.getState());
        expect(core.inErrorState).toBe(true);
        expect(core.loadError).toBe(CORE_START_FAILED_MESSAGE);
    });

    it("tries a hung handshake again with a fresh worker, and loads", async () => {
        config.coreBootMaxAttempts = 2;
        config.coreHandshakeWatchdogMs = 50;
        const fresh = fakeWorker();
        let store!: ReturnType<typeof createDoenetStore>;
        config.__doenetTestCoreInitHook = (phase: string, attempt: number) => {
            if (phase !== "handshake") return undefined;
            if (attempt === 0) {
                // This attempt's budget is already set, and it hangs past
                // it. Each handshake reads its own budget, so the retry gets
                // one a busy runner can't spend: only the hung one times out.
                config.coreHandshakeWatchdogMs = SLOW_RUNNER_BUDGET_MS;
                return new Promise(() => {});
            }
            // The retry's worker, where a page would start a new one.
            store.instance.worker = fresh as any;
            return undefined;
        };
        const hung = fakeWorker();
        const made = storeWith(hung);
        store = made.store;

        await load(store);

        expect(made.terminate).toHaveBeenCalledTimes(1);
        expect(made.failed).not.toHaveBeenCalled();
        expect(hung.setSource).not.toHaveBeenCalled();
        expect(fresh.setSource).toHaveBeenCalledTimes(1);
        expect(fresh.initialize).toHaveBeenCalledTimes(1);
        expect(fresh.returnDast).toHaveBeenCalledTimes(1);
        expect(coreSelector(store.getState()).inErrorState).toBe(false);
    });

    it("a load that overtakes a hung one ends its retries, and the hung one tells the host nothing", async () => {
        config.coreBootMaxAttempts = 2;
        config.coreHandshakeWatchdogMs = 50;
        let entered!: () => void;
        const hung = new Promise<void>((r) => (entered = r));
        let hangs = 1;
        config.__doenetTestCoreInitHook = (phase: string) => {
            if (phase !== "handshake" || hangs-- <= 0) return undefined;
            // The hung load keeps its 50 ms budget; the second gets one a
            // busy runner can't spend, so only the hung one can time out.
            config.coreHandshakeWatchdogMs = SLOW_RUNNER_BUDGET_MS;
            entered();
            return new Promise(() => {});
        };
        const worker = fakeWorker();
        const { store, failed, terminate } = storeWith(worker);

        // The first load hangs in its handshake; a second (a remount, as
        // SPLICE.getState's restore does) starts before its budget is spent.
        const first = load(store);
        await hung;
        const second = load(store);
        await Promise.all([first, second]);
        // Past the first's budget and any retry it might have made.
        await new Promise((r) => setTimeout(r, 300));

        expect(failed).not.toHaveBeenCalled();
        expect(terminate).not.toHaveBeenCalled();
        expect(worker.setSource).toHaveBeenCalledTimes(1);
        expect(worker.returnDast).toHaveBeenCalledTimes(1);
        expect(coreSelector(store.getState()).inErrorState).toBe(false);
    });

    it("on a page running more handshakes than cores, ends a hung one as busy, not wedged (#1711)", async () => {
        config.coreBootMaxAttempts = 1;
        config.coreHandshakeWatchdogMs = 50;
        config.__doenetTestCoreInitHook = (phase: string) =>
            phase === "handshake" ? new Promise(() => {}) : undefined;
        const cores = vi
            .spyOn(navigator, "hardwareConcurrency", "get")
            .mockReturnValue(1);
        const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
        try {
            // Two documents' handshakes at once, on one core.
            const first = storeWith(fakeWorker());
            const second = storeWith(fakeWorker());
            await Promise.all([load(first.store), load(second.store)]);
            // Ended, but a shared worker under them goes on taking cores.
            expect(first.terminate.mock.calls).toEqual([[false]]);
            expect(second.terminate.mock.calls).toEqual([[false]]);
            // One alone on the same core is taken for wedged.
            const alone = storeWith(fakeWorker());
            await load(alone.store);
            expect(alone.terminate.mock.calls).toEqual([[true]]);
        } finally {
            cores.mockRestore();
            warn.mockRestore();
        }
    });

    it("keeps the document when a rebuild supersedes a failing state load", async () => {
        // Ported from bootSupersession's case: a load overtaken while it
        // reads the saved state fails later, and that is not the
        // successor's to show.
        let fail: ((e: Error) => void) | undefined;
        let loads = 0;
        config.__doenetTestCoreInitHook = (phase: string) => {
            if (phase !== "stateLoad") return undefined;
            loads++;
            return loads === 1
                ? new Promise<void>((_, reject) => (fail = reject))
                : undefined;
        };
        const worker = fakeWorker();
        const { store, failed, terminate } = storeWith(worker);
        const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
        try {
            const first = store.dispatch(
                dastActions.setSourceAndStartWorker({
                    source: "<p>first</p>",
                    flags: defaultFlags,
                }) as any,
            );
            await vi.waitFor(() => expect(loads).toBe(1));
            await store.dispatch(
                dastActions.setSourceAndStartWorker({
                    source: "<p>rebuilt</p>",
                    flags: defaultFlags,
                }) as any,
            );
            expect(worker.returnDast).toHaveBeenCalledTimes(1);
            fail!(new Error("state load failed after being superseded"));
            await first;

            const core = coreSelector(store.getState());
            expect(core.inErrorState).toBe(false);
            expect(core.loadError).toBeFalsy();
            expect(failed).not.toHaveBeenCalled();
            expect(terminate).not.toHaveBeenCalled();
            expect(
                worker.setSource.mock.calls.map((c: any[]) => c[0].source),
            ).toEqual(["<p>rebuilt</p>"]);
        } finally {
            warn.mockRestore();
        }
    });

    it("does not abort an evaluation that is slow but alive: only the handshake is time-boxed", async () => {
        // Ported from viewerRenderStall's case.
        config.coreHandshakeWatchdogMs = 50;
        config.__doenetTestCoreInitHook = (phase: string) =>
            phase === "generate"
                ? new Promise((r) => setTimeout(r, 300))
                : undefined;
        const worker = fakeWorker();
        const { store, failed, terminate } = storeWith(worker);

        await load(store);

        expect(worker.returnDast).toHaveBeenCalledTimes(1);
        expect(worker.initialize).toHaveBeenCalledTimes(1);
        expect(failed).not.toHaveBeenCalled();
        expect(terminate).not.toHaveBeenCalled();
        expect(coreSelector(store.getState()).inErrorState).toBe(false);
    });

    it("fails at once, without retrying, a handshake that fails rather than hangs", async () => {
        const phases: string[] = [];
        config.__doenetTestCoreInitHook = (phase: string) => {
            phases.push(phase);
        };
        const worker = fakeWorker({
            initialize: vi.fn(async () => {
                throw new Error("no core");
            }),
        });
        const { store, failed, terminate } = storeWith(worker);
        const warn = vi.spyOn(console, "warn").mockImplementation(() => {});

        await load(store);
        warn.mockRestore();

        expect(failed).toHaveBeenCalledTimes(1);
        expect(terminate).not.toHaveBeenCalled();
        expect(phases).toEqual(["stateLoad", "handshake"]);
        expect(worker.returnDast).not.toHaveBeenCalled();
        expect(coreSelector(store.getState()).loadError).toBe("no core");
    });

    for (const phase of ["stateLoad", "handshake", "generate"]) {
        it(`shows a document that could not be built, raised at ${phase}, as one, and tells the host once`, async () => {
            // `docViewerDocument.cy.js`'s build-failure cases (#3996).
            config.__doenetTestCoreInitHook = (at: string) => {
                if (at === phase) {
                    const err = new Error("the cause");
                    err.name = "DoenetDocumentBuildError";
                    throw err;
                }
            };
            const worker = fakeWorker();
            const { store, failed } = storeWith(worker);

            await load(store);

            expect(failed).toHaveBeenCalledTimes(1);
            expect(worker.returnDast).not.toHaveBeenCalled();
            const core = coreSelector(store.getState());
            expect(core.inErrorState).toBe(true);
            expect(core.loadError).toBe("the cause");
            expect(core.loadErrorKind).toBe("document");
        });
    }

    it("shows a file that could not be loaded as that, and stops", async () => {
        const worker = fakeWorker({
            setSource: vi.fn(async () => {
                const err = new Error("HTTP 404 fetching /cells_wasm_bg.wasm");
                err.name = "DoenetMissingFileError";
                throw err;
            }),
        });
        const { store, failed } = storeWith(worker);
        const error = vi.spyOn(console, "error").mockImplementation(() => {});
        await load(store);
        error.mockRestore();

        expect(failed).toHaveBeenCalledTimes(1);
        expect(worker.returnDast).not.toHaveBeenCalled();
        const core = coreSelector(store.getState());
        expect(core.loadErrorKind).toBe("file");
        expect(
            missingFileMessage((_k, _a, text) => text!, core.loadError!),
        ).toBe(
            "This document could not be started, because a file it needs could not be loaded. Please reload the page. (HTTP 404 fetching /cells_wasm_bg.wasm)",
        );
    });

    it("stops a document whose math engine could not be loaded, and says which file", async () => {
        const err = new Error("math_expressions_wasm_bg.wasm: HTTP 404");
        err.name = "DoenetMissingFileError";
        mathEngine.init.mockRejectedValueOnce(err);
        const worker = fakeWorker();
        const { store, failed } = storeWith(worker);
        const error = vi.spyOn(console, "error").mockImplementation(() => {});
        await load(store);
        error.mockRestore();

        expect(failed).toHaveBeenCalledTimes(1);
        expect(worker.setSource).not.toHaveBeenCalled();
        expect(worker.returnDast).not.toHaveBeenCalled();
        const core = coreSelector(store.getState());
        expect(core.loadErrorKind).toBe("file");
        expect(core.loadError).toBe("math_expressions_wasm_bg.wasm: HTTP 404");
    });

    it("shows any other failure of the seam as its message alone", async () => {
        config.__doenetTestCoreInitHook = (at: string) => {
            if (at === "generate") throw new Error("plain");
        };
        const { store, failed } = storeWith(fakeWorker());

        await load(store);

        expect(failed).toHaveBeenCalledTimes(1);
        const core = coreSelector(store.getState());
        expect(core.loadError).toBe("plain");
        expect(core.loadErrorKind).toBe(null);
    });
});

describe("the worker's wasm on a slow connection (#6009)", () => {
    const EMPTY_WASM = new Uint8Array([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]);
    let urls = 0;
    /** The answer to the wasm's fetch, when a test sends it. */
    let arrive: (response: Response) => void;
    let fail: (e: Error) => void;
    let warn: ReturnType<typeof vi.spyOn>;
    const workerUrl = config.doenetCellsWorkerUrl;

    beforeEach(() => {
        vi.useFakeTimers({ shouldAdvanceTime: true });
        warn = vi.spyOn(console, "warn").mockImplementation(() => {});
        const url = `https://cdn.example/slow-${urls++}/cells_wasm_bg.wasm`;
        const realFetch = globalThis.fetch;
        vi.stubGlobal("fetch", (input: any, init: any) =>
            String(input) === url
                ? new Promise<Response>((resolve, reject) => {
                      arrive = resolve;
                      fail = reject;
                  })
                : realFetch(input, init),
        );
        config.doenetCellsWorkerUrl = url.replace(
            "cells_wasm_bg.wasm",
            "index.js",
        );
    });
    afterEach(() => {
        vi.useRealTimers();
        vi.unstubAllGlobals();
        warn.mockRestore();
        delete config.coreBootMaxAttempts;
        config.doenetCellsWorkerUrl = workerUrl;
    });

    /** A load whose worker waits for the page's wasm, as one just started. */
    function slowLoad(overrides: Record<string, unknown> = {}) {
        const setWasmModule = vi.fn(async () => true);
        const worker = {
            ...fakeWorker(),
            setWasmModule,
            ...overrides,
        };
        const made = storeWith(worker);
        made.store.instance.workerWantsWasm = true;
        const core = () => coreSelector(made.store.getState());
        return { ...made, worker, core, done: load(made.store) };
    }

    it("waits for a download longer than the handshake's budget, and says so meanwhile", async () => {
        const { worker, terminate, failed, core, done } = slowLoad();
        await vi.advanceTimersByTimeAsync(SLOW_DOWNLOAD_NOTICE_MS - 1_000);
        expect(core().stillLoading).toBe(false);
        await vi.advanceTimersByTimeAsync(
            4 * DEFAULT_CORE_HANDSHAKE_WATCHDOG_MS,
        );
        expect(core().stillLoading).toBe(true);
        expect(terminate).not.toHaveBeenCalled();
        expect(worker.setSource).not.toHaveBeenCalled();

        arrive(new Response(EMPTY_WASM));
        await done;
        expect(worker.setWasmModule).toHaveBeenCalledTimes(1);
        expect(worker.returnDast).toHaveBeenCalledTimes(1);
        expect(core().stillLoading).toBe(false);
        expect(core().inErrorState).toBe(false);
        expect(failed).not.toHaveBeenCalled();
    });

    it("still ends a worker that hangs once it could have its wasm", async () => {
        config.coreBootMaxAttempts = 1;
        const { terminate, core, done } = slowLoad({
            setWasmModule: vi.fn(() => new Promise(() => {})),
        });
        await vi.advanceTimersByTimeAsync(
            2 * DEFAULT_CORE_HANDSHAKE_WATCHDOG_MS,
        );
        expect(terminate).not.toHaveBeenCalled();
        arrive(new Response(EMPTY_WASM));
        await vi.advanceTimersByTimeAsync(
            DEFAULT_CORE_HANDSHAKE_WATCHDOG_MS + 1_000,
        );
        await done;
        expect(terminate).toHaveBeenCalledTimes(1);
        expect(core().loadError).toBe(CORE_START_FAILED_MESSAGE);
    });

    it("gives up on a download that never ends, as a file that is missing", async () => {
        const { failed, core, done } = slowLoad();
        await vi.advanceTimersByTimeAsync(DOWNLOAD_LIMIT_MS + 1_000);
        await done;
        expect(core().loadErrorKind).toBe("file");
        expect(core().stillLoading).toBe(false);
        expect(failed).toHaveBeenCalledTimes(1);
    });

    it("shows a download that fails at once, as the worker, left to fetch its own, says it", async () => {
        const missing = new Error("404 x.wasm");
        missing.name = "DoenetMissingFileError";
        const { failed, core, done } = slowLoad({
            initialize: vi.fn(async () => {
                throw missing;
            }),
        });
        await vi.waitFor(() => expect(fail).toBeTruthy());
        fail(new TypeError("offline"));
        await done;
        expect(core().loadErrorKind).toBe("file");
        expect(core().loadError).toBe("404 x.wasm");
        expect(failed).toHaveBeenCalledTimes(1);
    });

    it("has a load that overtakes another wait for the same download", async () => {
        const { store, worker, core, done } = slowLoad();
        await vi.advanceTimersByTimeAsync(5_000);
        const second = load(store);
        await vi.advanceTimersByTimeAsync(
            2 * DEFAULT_CORE_HANDSHAKE_WATCHDOG_MS,
        );
        expect(worker.setSource).not.toHaveBeenCalled();
        expect(core().stillLoading).toBe(true);
        arrive(new Response(EMPTY_WASM));
        await Promise.all([done, second]);
        expect(worker.setSource).toHaveBeenCalledTimes(1);
        expect(worker.returnDast).toHaveBeenCalledTimes(1);
        expect(core().stillLoading).toBe(false);
        expect(core().inErrorState).toBe(false);
    });
});
