// @vitest-environment jsdom
/**
 * The prototype's `DoenetML` hands a host what `DoenetViewer` does (#2918):
 * the worker is initialized with the attempt and the saved state, and its
 * reports of score and state, its events and its requests to view a
 * solution reach the host's callbacks, or the SPLICE messages
 * `DoenetViewer` posts. After the load, the host gets the variant, the
 * structure and `initializedCallback`.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
    flushPendingStateReport,
    listenForFlushState,
    listenForPageHide,
    listenForSubmitAllAnswers,
    reportScoreAndState,
    requestSolutionView,
    sendEvent,
    withErrorsAndWarnings,
} from "../src/host";
import type { HostSettings } from "../src/host";
import { createDoenetStore } from "../src/state/store";
import type { DoenetStore } from "../src/state/store";
import { coreThunks } from "../src/state/redux-slices/core/thunks";
import { _coreReducerActions } from "../src/state/redux-slices/core";
import { defaultFlags } from "../src/DoenetML";
import {
    _dastReducerActions,
    dastActions,
} from "../src/state/redux-slices/dast";
import { doenetGlobalConfig } from "../src/global-config";
import { terminateWorker } from "../src/state/instance";

const HOST: HostSettings = {
    activityId: "act",
    docId: "doc",
    attemptNumber: 3,
    messageParent: false,
};

/** The messages posted to this window. */
function postedMessages() {
    const post = vi.spyOn(window, "postMessage").mockImplementation(() => {});
    return {
        get messages() {
            return post.mock.calls.map(([message]) => message as any);
        },
        stop: () => post.mockRestore(),
    };
}

describe("the prototype's host API", () => {
    // Each test's document has a store of its own, with its host.
    let store: DoenetStore;
    beforeEach(() => {
        store = createDoenetStore({ host: HOST });
    });

    it("answers SPLICE.flushState once the worker has reported its state (#3996)", async () => {
        const flushState = vi.fn(async () => true);
        store.instance.worker = { flushState } as any;
        const stop = listenForFlushState(store.instance);
        const posted = postedMessages();
        const ask = (origin: string) =>
            window.dispatchEvent(
                new MessageEvent("message", {
                    data: { subject: "SPLICE.flushState", message_id: "m1" },
                    origin,
                }),
            );

        ask("https://elsewhere.example");
        ask(window.location.origin);
        await vi.waitFor(() => expect(posted.messages).toHaveLength(1));
        expect(flushState).toHaveBeenCalledTimes(1);
        expect(posted.messages[0]).toEqual({
            subject: "SPLICE.flushState.response",
            activity_id: "act",
            doc_id: "doc",
            message_id: "m1",
            success: true,
            hadState: true,
        });

        // No worker: nothing to report, and the host may go on.
        store.instance.worker = undefined;
        ask(window.location.origin);
        await vi.waitFor(() => expect(posted.messages).toHaveLength(2));
        expect(posted.messages[1].hadState).toBe(false);
        stop();
        posted.stop();
    });

    it("calls the deprecated setErrorsAndWarningsCallback beside setDiagnosticsCallback, as DoenetViewer does", () => {
        const error = { type: "error", message: "e" } as any;
        const warning = { type: "warning", message: "w" } as any;
        const info = { type: "info", message: "i" } as any;
        const setDiagnosticsCallback = vi.fn();
        const setErrorsAndWarningsCallback = vi.fn();

        expect(withErrorsAndWarnings(setDiagnosticsCallback, undefined)).toBe(
            setDiagnosticsCallback,
        );
        withErrorsAndWarnings(
            setDiagnosticsCallback,
            setErrorsAndWarningsCallback,
        )!([error, warning, info], "src");
        expect(setDiagnosticsCallback).toHaveBeenCalledWith(
            [error, warning, info],
            "src",
        );
        expect(setErrorsAndWarningsCallback).toHaveBeenCalledWith({
            errors: [error],
            warnings: [warning],
        });

        // Alone, too.
        withErrorsAndWarnings(undefined, setErrorsAndWarningsCallback)!(
            [warning],
            "src",
        );
        expect(setErrorsAndWarningsCallback).toHaveBeenLastCalledWith({
            errors: [],
            warnings: [warning],
        });
    });

    it("answers SPLICE.submitAllAnswers by submitting the document's answers, as DocViewer does", async () => {
        const dispatchAction = vi.fn(async () => ({ payload: {} }));
        store.instance.worker = {
            dispatchAction,
            returnDiagnostics: async () => [],
        } as any;
        store.dispatch(
            _dastReducerActions._setFlatDastRoot({
                type: "root",
                children: [{ type: "element", id: 0 }],
                elements: [
                    {
                        type: "element",
                        name: "document",
                        children: [],
                        data: { id: 0, props: {} },
                    },
                ],
                warnings: [],
            } as any),
        );
        const stop = listenForSubmitAllAnswers(
            store.instance,
            () => store.dispatch(coreThunks.submitAllAnswers()),
            () => store.instance.worker != null,
        );
        const posted = postedMessages();
        const ask = (origin: string) =>
            window.dispatchEvent(
                new MessageEvent("message", {
                    data: { subject: "SPLICE.submitAllAnswers" },
                    origin,
                }),
            );

        ask("https://elsewhere.example");
        ask(window.location.origin);
        await vi.waitFor(() => expect(posted.messages).toHaveLength(1));
        expect(dispatchAction).toHaveBeenCalledTimes(1);
        expect(dispatchAction).toHaveBeenCalledWith({
            component: "document",
            componentIdx: 0,
            actionName: "submitAllAnswers",
            args: {},
        });
        expect(posted.messages[0]).toEqual({
            subject: "SPLICE.submitAllAnswers.response",
            success: true,
        });

        // An action that fails is answered as failed.
        dispatchAction.mockRejectedValueOnce(new Error("no"));
        const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
        ask(window.location.origin);
        await vi.waitFor(() => expect(posted.messages).toHaveLength(2));
        expect(posted.messages[1].success).toBe(false);
        warn.mockRestore();

        // No document loaded: no answer, as DocViewer gives none without a
        // core.
        store.instance.worker = undefined;
        ask(window.location.origin);
        await new Promise((r) => setTimeout(r, 20));
        expect(posted.messages).toHaveLength(2);
        stop();
        posted.stop();
    });

    it("hands the host what the throttle holds back when the page hides, at once and once (#1726)", () => {
        const stop = listenForPageHide(store.instance);
        const posted = postedMessages();
        const heard: any[] = [];
        const listener = (e: MessageEvent) => heard.push(e);
        window.addEventListener("message", listener);

        // Nothing held back: nothing to hand over.
        window.dispatchEvent(new Event("pagehide"));
        expect(heard).toHaveLength(0);

        store.instance.pendingStateReport = { score: 0.5, state: { s: 1 } };
        window.dispatchEvent(new Event("pagehide"));
        // Delivered as the event was dispatched, not queued: a page being
        // unloaded never runs a queued task.
        expect(heard).toHaveLength(1);
        expect(heard[0].data).toMatchObject({
            subject: "SPLICE.reportScoreAndState",
            score: 0.5,
            state: { s: 1 },
            activity_id: "act",
            doc_id: "doc",
        });
        expect(heard[0].origin).toBe(window.location.origin);
        expect(heard[0].source).toBe(window);
        expect(posted.messages).toHaveLength(0);
        expect(store.instance.pendingStateReport).toBeUndefined();

        // A hidden page hands it over too, and an ordinary unload's second
        // event finds nothing left.
        store.instance.pendingStateReport = { score: 1, state: { s: 2 } };
        const visibility = vi
            .spyOn(document, "visibilityState", "get")
            .mockReturnValue("hidden");
        document.dispatchEvent(new Event("visibilitychange"));
        window.dispatchEvent(new Event("pagehide"));
        expect(heard.map((e) => e.data.state)).toEqual([{ s: 1 }, { s: 2 }]);
        visibility.mockRestore();

        stop();
        store.instance.pendingStateReport = { score: 1, state: { s: 3 } };
        window.dispatchEvent(new Event("pagehide"));
        expect(heard).toHaveLength(2);
        window.removeEventListener("message", listener);
        posted.stop();
    });

    it("hands a host's callback what the throttle holds back", () => {
        const callback = vi.fn();
        store.instance.host = {
            ...HOST,
            reportScoreAndStateCallback: callback,
        };
        store.instance.pendingStateReport = { score: 0.5, state: { s: 1 } };
        flushPendingStateReport(store.instance);
        flushPendingStateReport(store.instance);
        expect(callback).toHaveBeenCalledTimes(1);
        expect(callback).toHaveBeenCalledWith({
            score: 0.5,
            state: { s: 1 },
            activityId: "act",
            docId: "doc",
        });
    });

    it("hands the host what the throttle holds back when the worker doesn't end in time", async () => {
        vi.useFakeTimers();
        const callback = vi.fn();
        store.instance.host = {
            ...HOST,
            reportScoreAndStateCallback: callback,
        };
        const end = vi.fn();
        store.instance.worker = {
            terminate: () => new Promise(() => {}),
        } as any;
        store.instance.terminate = end;
        store.instance.pendingStateReport = { score: 0, state: { s: 1 } };
        const ended = terminateWorker(store.instance);
        await vi.runAllTimersAsync();
        await ended;
        expect(end).toHaveBeenCalled();
        expect(callback).toHaveBeenCalledTimes(1);
        vi.useRealTimers();
    });

    it("keeps the worker's mirror of what its throttle holds back, which its next report takes away", async () => {
        const reporters: Record<string, (r: any) => void> = {};
        store.instance.worker = {
            initialize: vi.fn(async () => {}),
            setStateReporter: vi.fn((r) => (reporters.report = r)),
            setPendingStateReporter: vi.fn((r) => (reporters.pending = r)),
            setEventSender: vi.fn(),
            setSolutionViewRequester: vi.fn(),
        } as any;
        const callback = vi.fn();
        store.instance.host = {
            ...HOST,
            reportScoreAndStateCallback: callback,
        };
        await store.dispatch(coreThunks.setFlags({ flags: defaultFlags }));

        reporters.pending({ score: 0, state: { s: 1 } });
        expect(callback).not.toHaveBeenCalled();
        expect(store.instance.pendingStateReport?.state).toMatchObject({
            s: 1,
        });
        reporters.report({ score: 0, state: { s: 2 } });
        expect(callback).toHaveBeenCalledTimes(1);
        expect(store.instance.pendingStateReport).toBeUndefined();
    });

    it("hands a report to reportScoreAndStateCallback, with the attempt's ids", () => {
        const callback = vi.fn();
        reportScoreAndState(
            { ...HOST, reportScoreAndStateCallback: callback },
            { score: 0.5, state: { s: 1 } },
        );
        expect(callback).toHaveBeenCalledWith({
            score: 0.5,
            state: { s: 1 },
            activityId: "act",
            docId: "doc",
        });
    });

    it("posts a report, an event and a solution request as SPLICE messages without callbacks", async () => {
        const posted = postedMessages();
        reportScoreAndState(HOST, { score: 1, state: "x" });
        sendEvent(HOST, { verb: "submitted" });
        const allowed = requestSolutionView(HOST, 7);
        const request = posted.messages.find(
            (m) => m.subject === "SPLICE.requestSolutionView",
        );
        expect(request).toMatchObject({
            activity_id: "act",
            doc_id: "doc",
            attempt_number: 3,
            component_idx: 7,
        });
        // Another request's answer is not this one's.
        for (const messageId of ["other", request.message_id]) {
            window.dispatchEvent(
                new MessageEvent("message", {
                    data: {
                        subject: "SPLICE.requestSolutionView.response",
                        messageId,
                        allowView: messageId !== "other",
                    },
                }),
            );
        }
        expect(await allowed).toEqual({ allowView: true });
        const messages = posted.messages;
        posted.stop();

        expect(messages).toContainEqual(
            expect.objectContaining({
                subject: "SPLICE.reportScoreAndState",
                score: 1,
                state: "x",
                activity_id: "act",
                doc_id: "doc",
            }),
        );
        expect(messages).toContainEqual(
            expect.objectContaining({
                subject: "SPLICE.sendEvent",
                name: "submitted",
                data: { verb: "submitted" },
            }),
        );
    });

    it("initializes the worker with the attempt and tells the host of the load", async () => {
        const calls: Record<string, unknown[]> = {};
        const record =
            (name: string) =>
            (...args: unknown[]) => {
                calls[name] = args;
            };
        const worker = {
            initialize: vi.fn(async () => {}),
            setStateReporter: vi.fn(record("setStateReporter")),
            setEventSender: vi.fn(record("setEventSender")),
            setSolutionViewRequester: vi.fn(record("setSolutionViewRequester")),
            returnDast: vi.fn(async () => ({
                type: "root",
                children: [],
                elements: [],
                warnings: [],
                errors: [],
            })),
            generatedVariant: vi.fn(async () => ({
                variantInfo: { index: 2 },
                allPossibleVariants: ["a", "b"],
                activityId: "act",
                docId: "doc",
            })),
            documentStructure: vi.fn(async () => ({
                activityId: "act",
                docId: "doc",
                args: { allPossibleVariants: ["a", "b"] },
            })),
            setCoreType: vi.fn(),
        };
        store.instance.worker = worker as any;

        const generatedVariantCallback = vi.fn();
        const documentStructureCallback = vi.fn();
        const initializedCallback = vi.fn();
        const reportScoreAndStateCallback = vi.fn();
        store.instance.host = {
            ...HOST,
            generatedVariantCallback,
            documentStructureCallback,
            initializedCallback,
            reportScoreAndStateCallback,
        };

        const attempt = {
            activityId: "act",
            docId: "doc",
            attemptNumber: 3,
            requestedVariantIndex: 2,
            initialState: { state: "saved" },
        };
        await store.dispatch(
            coreThunks.setFlags({ flags: defaultFlags, attempt }),
        );
        await store.dispatch(coreThunks.retrieveDast());

        expect(worker.initialize).toHaveBeenCalledWith({
            flags: defaultFlags,
            ...attempt,
        });
        // The worker's reports go to this document's host.
        (calls.setStateReporter?.[0] as any)({ score: 1, state: "s" });
        expect(reportScoreAndStateCallback).toHaveBeenCalledWith({
            score: 1,
            state: "s",
            activityId: "act",
            docId: "doc",
        });
        expect(calls.setEventSender?.[0]).toBeTypeOf("function");
        expect(calls.setSolutionViewRequester?.[0]).toBeTypeOf("function");
        expect(generatedVariantCallback).toHaveBeenCalledWith({
            variantInfo: { index: 2 },
            allPossibleVariants: ["a", "b"],
            activityId: "act",
            docId: "doc",
        });
        expect(documentStructureCallback).toHaveBeenCalledWith({
            activityId: "act",
            docId: "doc",
            args: { allPossibleVariants: ["a", "b"] },
        });
        expect(initializedCallback).toHaveBeenCalledWith({
            activityId: "act",
            docId: "doc",
        });
    });

    it("tells the host when the load fails", async () => {
        const worker = {
            initialize: vi.fn(async () => {}),
            setStateReporter: vi.fn(),
            setEventSender: vi.fn(),
            setSolutionViewRequester: vi.fn(),
            returnDast: vi.fn(async () => {
                throw Error("no load");
            }),
            setCoreType: vi.fn(),
        };
        store.instance.worker = worker as any;
        const setIsInErrorState = vi.fn();
        const initializedCallback = vi.fn();
        store.instance.host = {
            ...HOST,
            setIsInErrorState,
            initializedCallback,
        };
        vi.spyOn(console, "error").mockImplementation(() => {});

        await store.dispatch(coreThunks.retrieveDast());

        expect(setIsInErrorState).toHaveBeenCalledWith(true);
        expect(initializedCallback).not.toHaveBeenCalled();
        // What failed, for the page to show in place of the document.
        expect(store.getState().core.loadError).toBe("no load");
    });

    /** A worker whose `setSource` and `returnDast` fail while `fail` says. */
    function failingWorker(fail: { setSource: boolean; returnDast: boolean }) {
        const worker = {
            setSource: vi.fn(async () => {
                if (fail.setSource) throw Error("no source");
            }),
            initialize: vi.fn(async () => {}),
            setStateReporter: vi.fn(),
            setEventSender: vi.fn(),
            setSolutionViewRequester: vi.fn(),
            returnDast: vi.fn(async () => {
                if (fail.returnDast) throw Error("no load");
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
            setCoreType: vi.fn(),
        };
        store.instance.worker = worker as any;
        store.dispatch(_coreReducerActions._setInErrorState(false));
        vi.spyOn(console, "warn").mockImplementation(() => {});
        vi.spyOn(console, "error").mockImplementation(() => {});
    }

    function load(attemptNumber: number) {
        return store.dispatch(
            dastActions.setSourceAndStartWorker({
                source: "<p>a</p>",
                flags: defaultFlags,
                attempt: { attemptNumber },
            }),
        );
    }

    it("tells the host the error is over when the document reloads", async () => {
        const fail = { setSource: false, returnDast: true };
        failingWorker(fail);
        const setIsInErrorState = vi.fn();
        store.instance.host = { ...HOST, setIsInErrorState };

        await load(1);
        expect(setIsInErrorState.mock.calls).toEqual([[true]]);
        expect(store.getState().core.inErrorState).toBe(true);
        expect(store.getState().core.loadError).toBe("no load");

        // Another attempt, which loads, as `DoenetViewer` does.
        fail.returnDast = false;
        await load(2);
        expect(setIsInErrorState.mock.calls).toEqual([[true], [false]]);
        expect(store.getState().core.inErrorState).toBe(false);
        expect(store.getState().core.loadError).toBe(null);

        // A reload with no error before it tells the host nothing.
        await load(3);
        expect(setIsInErrorState.mock.calls).toEqual([[true], [false]]);
    });

    it("tells the host when the worker cannot take the source", async () => {
        failingWorker({ setSource: true, returnDast: false });
        const setIsInErrorState = vi.fn();
        store.instance.host = { ...HOST, setIsInErrorState };

        await load(1);
        expect(setIsInErrorState.mock.calls).toEqual([[true]]);
        expect(store.getState().core.inErrorState).toBe(true);
        expect(store.getState().core.loadError).toBe("no source");
    });

    it("tells the host once a load when the load fails (coreStartFailedCallback)", async () => {
        const fail = { setSource: false, returnDast: true };
        failingWorker(fail);
        const coreStartFailedCallback = vi.fn();
        const initializedCallback = vi.fn();
        store.instance.host = {
            ...HOST,
            coreStartFailedCallback,
            initializedCallback,
        };

        await load(1);
        expect(coreStartFailedCallback.mock.calls).toEqual([
            [{ activityId: "act", docId: "doc" }],
        ]);
        expect(initializedCallback).not.toHaveBeenCalled();

        // Another load that fails is another report; one that loads is not.
        fail.setSource = true;
        await load(2);
        expect(coreStartFailedCallback).toHaveBeenCalledTimes(2);
        fail.setSource = false;
        fail.returnDast = false;
        await load(3);
        expect(coreStartFailedCallback).toHaveBeenCalledTimes(2);
        expect(initializedCallback).toHaveBeenCalledTimes(1);
    });

    it("replaces the diagnostics with none of the source that failed (#3998)", async () => {
        const fail = { setSource: false, returnDast: false };
        failingWorker(fail);
        const setDiagnosticsCallback = vi.fn();
        const documentStructureCallback = vi.fn();
        store.instance.host = {
            ...HOST,
            setDiagnosticsCallback,
            documentStructureCallback,
        };
        const loadSource = (source: string) =>
            store.dispatch(
                dastActions.setSourceAndStartWorker({
                    source,
                    flags: defaultFlags,
                }),
            );

        await loadSource("<p>loads</p>");
        expect(setDiagnosticsCallback.mock.calls).toEqual([
            [[], "<p>loads</p>"],
        ]);

        // The editor shows none of the previous source's against this one,
        // and gets no structure to save, as with `DocViewer`.
        documentStructureCallback.mockClear();
        fail.returnDast = true;
        await loadSource("<p>fails</p>");
        expect(setDiagnosticsCallback.mock.calls[1]).toEqual([
            [],
            "<p>fails</p>",
        ]);
        expect(documentStructureCallback).not.toHaveBeenCalled();

        // Once a load, as `coreStartFailedCallback`.
        fail.setSource = true;
        await loadSource("<p>fails again</p>");
        expect(setDiagnosticsCallback.mock.calls[2]).toEqual([
            [],
            "<p>fails again</p>",
        ]);
        expect(setDiagnosticsCallback).toHaveBeenCalledTimes(3);

        // The worker still holds the first document, whose elements tell it
        // as they go that they are out of view.
        const worker = store.instance.worker as any;
        worker.dispatchAction = vi.fn(async () => ({ payload: {} }));
        worker.diagnostics = vi.fn(async () => [{ type: "error" }]);
        await store.dispatch(
            coreThunks.dispatchAction({
                component: "p",
                componentIdx: 1,
                actionName: "recordVisibilityChange",
                args: { isVisible: false },
            } as any),
        );
        expect(worker.dispatchAction).not.toHaveBeenCalled();
        expect(setDiagnosticsCallback).toHaveBeenCalledTimes(3);
    });

    it("tells the host when the worker cannot be created", async () => {
        const url = doenetGlobalConfig.doenetCellsWorkerUrl;
        doenetGlobalConfig.doenetCellsWorkerUrl = null;
        vi.spyOn(console, "warn").mockImplementation(() => {});
        const coreStartFailedCallback = vi.fn();
        const setIsInErrorState = vi.fn();
        store.instance.host = {
            ...HOST,
            coreStartFailedCallback,
            setIsInErrorState,
        };
        try {
            await load(1);
        } finally {
            doenetGlobalConfig.doenetCellsWorkerUrl = url;
        }
        expect(setIsInErrorState.mock.calls).toEqual([[true]]);
        expect(coreStartFailedCallback.mock.calls).toEqual([
            [{ activityId: "act", docId: "doc" }],
        ]);
    });

    it("hands the host the diagnostics after a load, and after an action that changes them", async () => {
        const loaded = [
            {
                type: "warning",
                level: 1,
                message: "careful",
                position: {
                    start: { line: 1, column: 1, offset: 0 },
                    end: { line: 1, column: 9, offset: 8 },
                },
            },
        ];
        let now: unknown[] = loaded;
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
                diagnostics: loaded,
            })),
            dispatchAction: vi.fn(async () => ({ payload: {} })),
            diagnostics: vi.fn(async () => now),
            generatedVariant: vi.fn(async () => null),
            variant: vi.fn(async () => null),
            documentStructure: vi.fn(async () => null),
            setCoreType: vi.fn(),
        };
        store.instance.worker = worker as any;
        const setDiagnosticsCallback = vi.fn();
        store.instance.host = { ...HOST, setDiagnosticsCallback };

        await load(1);
        expect(setDiagnosticsCallback.mock.calls).toEqual([
            [loaded, "<p>a</p>"],
        ]);

        const action = {
            component: "textInput",
            actionName: "updateImmediateValue",
            componentIdx: 1,
        };
        // An action that leaves them as they were: no call.
        await store.dispatch(coreThunks.dispatchAction(action));
        expect(setDiagnosticsCallback).toHaveBeenCalledTimes(1);
        // One that clears them: the empty list.
        now = [];
        await store.dispatch(coreThunks.dispatchAction(action));
        expect(setDiagnosticsCallback.mock.calls[1]).toEqual([[], "<p>a</p>"]);
        expect(setDiagnosticsCallback).toHaveBeenCalledTimes(2);
    });

    it("drops what a load another has overtaken reports", async () => {
        // The first load's `returnDast` waits until the second has loaded.
        let finishFirst = () => {};
        const firstDone = new Promise<void>((done) => {
            finishFirst = done;
        });
        const dast = (text: string) => ({
            type: "root",
            children: [0],
            elements: [
                {
                    type: "element",
                    name: "p",
                    attributes: {},
                    children: [text],
                    data: { id: 0 },
                },
            ],
            warnings: [],
            diagnostics: [],
        });
        const worker = {
            setSource: vi.fn(async () => {}),
            initialize: vi.fn(async () => {}),
            setStateReporter: vi.fn(),
            setEventSender: vi.fn(),
            setSolutionViewRequester: vi.fn(),
            returnDast: vi
                .fn()
                .mockImplementationOnce(async () => {
                    await firstDone;
                    return dast("first");
                })
                .mockImplementationOnce(async () => dast("second")),
            generatedVariant: vi.fn(async () => null),
            variant: vi.fn(async () => null),
            documentStructure: vi.fn(async () => null),
            setCoreType: vi.fn(),
        };
        store.instance.worker = worker as any;
        const setDiagnosticsCallback = vi.fn();
        const initializedCallback = vi.fn();
        store.instance.host = {
            ...HOST,
            setDiagnosticsCallback,
            initializedCallback,
        };
        const loadSource = (source: string) =>
            store.dispatch(
                dastActions.setSourceAndStartWorker({
                    source,
                    flags: defaultFlags,
                }),
            );

        const first = loadSource("<p>first</p>");
        await vi.waitFor(() => expect(worker.returnDast).toHaveBeenCalled());
        await loadSource("<p>second</p>");
        finishFirst();
        await first;

        expect(
            (store.getState().dast.flatDastRoot.elements[0] as any).children,
        ).toEqual(["second"]);
        expect(setDiagnosticsCallback.mock.calls).toEqual([
            [[], "<p>second</p>"],
        ]);
        expect(initializedCallback).toHaveBeenCalledTimes(1);
    });
});
