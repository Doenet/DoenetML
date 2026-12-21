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
    reportScoreAndState,
    requestSolutionView,
    sendEvent,
} from "../src/host";
import type { HostSettings } from "../src/host";
import { createDoenetStore } from "../src/state/store";
import type { DoenetStore } from "../src/state/store";
import { coreThunks } from "../src/state/redux-slices/core/thunks";
import { _coreReducerActions } from "../src/state/redux-slices/core";
import { defaultFlags } from "../src/DoenetML";
import { dastActions } from "../src/state/redux-slices/dast";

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
        vi.spyOn(console, "warn").mockImplementation(() => {});

        await store.dispatch(coreThunks.retrieveDast());

        expect(setIsInErrorState).toHaveBeenCalledWith(true);
        expect(initializedCallback).not.toHaveBeenCalled();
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

        // Another attempt, which loads, as `DoenetViewer` does.
        fail.returnDast = false;
        await load(2);
        expect(setIsInErrorState.mock.calls).toEqual([[true], [false]]);
        expect(store.getState().core.inErrorState).toBe(false);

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
    });
});
