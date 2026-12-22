// @vitest-environment jsdom
/**
 * `SPLICE.getState` (`src/splice-get-state.ts`, #3996): a host that sets
 * `allowLoadState` and passes no `initialState` is asked for the saved
 * state, and the document restarts from the first usable answer.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { DoenetMLWithStore } from "../src/DoenetML";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

function fakeWorker() {
    return {
        setSource: vi.fn(async () => {}),
        initialize: vi.fn(async (_: any) => {}),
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
}

/** Render `DoenetML` with `props`, and give the `SPLICE.getState`
 * requests it posts. */
async function mount(props: Record<string, unknown>) {
    const store = createDoenetStore();
    const worker = fakeWorker();
    store.instance.worker = worker as any;
    // jsdom delivers no message posted to the origin "/", so the posts are
    // read where they are made.
    const requests: any[] = [];
    const post = vi
        .spyOn(window, "postMessage")
        .mockImplementation((data: any) => {
            if (data?.subject === "SPLICE.getState") requests.push(data);
        });
    const root = createRoot(document.createElement("div"));
    await act(async () => {
        root.render(
            <DoenetMLWithStore
                store={store}
                doenetML="<p>a</p>"
                activityId="act"
                docId="doc"
                {...props}
            />,
        );
    });
    await vi.waitFor(() => expect(worker.initialize).toHaveBeenCalled());
    cleanups.push(async () => {
        post.mockRestore();
        await act(async () => root.unmount());
    });
    return { worker, requests };
}

const cleanups: (() => Promise<void>)[] = [];
afterEach(async () => {
    for (const c of cleanups.splice(0)) await c();
});

/** Answer as a host does, from this page. */
async function answer(data: Record<string, unknown>) {
    await act(async () => {
        window.dispatchEvent(
            new MessageEvent("message", {
                data: { subject: "SPLICE.getState.response", ...data },
                origin: window.location.origin,
            }),
        );
    });
}

const saved = { coreKind: "cells", state: "{}" };

describe("SPLICE.getState", () => {
    it("asks for the saved state, and restarts from the answer", async () => {
        const { worker, requests } = await mount({
            flags: { allowLoadState: true },
            attemptNumber: 2,
            userId: "u",
        });
        await vi.waitFor(() => expect(requests).toHaveLength(1));
        expect(requests[0]).toMatchObject({
            activity_id: "act",
            doc_id: "doc",
            attempt_number: 2,
            user_id: "u",
            domain_id: "Doenet",
        });
        expect(requests[0].cid).toEqual(expect.any(String));
        expect(worker.initialize.mock.calls[0][0].initialState).toBe(undefined);

        // Another request's answer, an error, and an answer with nothing
        // saved leave the request open.
        await answer({ message_id: "other", state: saved });
        await answer({ message_id: requests[0].message_id, error: "x" });
        await answer({ message_id: requests[0].message_id, state: null });
        expect(worker.initialize).toHaveBeenCalledTimes(1);

        await answer({ message_id: requests[0].message_id, state: saved });
        await vi.waitFor(() =>
            expect(worker.initialize).toHaveBeenCalledTimes(2),
        );
        expect(worker.initialize.mock.calls[1][0].initialState).toEqual(saved);

        // One request, one answer.
        await answer({
            message_id: requests[0].message_id,
            state: { coreKind: "cells", state: "later" },
        });
        expect(worker.initialize).toHaveBeenCalledTimes(2);
    });

    it("isn't asked without allowLoadState, with an initialState, or with allowLocalState", async () => {
        for (const props of [
            {},
            { flags: { allowLoadState: true }, initialState: saved },
            { flags: { allowLoadState: true }, initialState: null },
            { flags: { allowLoadState: true, allowLocalState: true } },
        ]) {
            const { requests } = await mount(props);
            await new Promise((r) => setTimeout(r, 20));
            expect(requests, JSON.stringify(props)).toHaveLength(0);
        }
    });
});
