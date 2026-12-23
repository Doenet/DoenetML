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
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { DoenetMLWithStore } from "../src/DoenetML";
import { cidFromText } from "@doenet/utils";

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

/** A state saved for `<p>a</p>`, the source every case loads. */
let saved: Record<string, unknown>;
beforeAll(async () => {
    saved = {
        coreKind: "cells",
        state: "{}",
        cid: await cidFromText("<p>a</p>"),
    };
});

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

        // Another request's answer, an error, an answer with nothing saved,
        // and a state saved for another source (or for none named) leave
        // the request open.
        await answer({ message_id: "other", state: saved });
        await answer({
            message_id: requests[0].message_id,
            state: { ...saved, cid: await cidFromText("<p>a</p>hello") },
        });
        await answer({
            message_id: requests[0].message_id,
            state: { coreKind: "cells", state: "{}" },
        });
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
            state: { ...saved, state: "later" },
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

    it("writes the source's cid into each state it reports", async () => {
        const { worker, requests } = await mount({
            flags: { allowSaveState: true },
        });
        const posted: any[] = [];
        const spy = window.postMessage as unknown as ReturnType<typeof vi.fn>;
        spy.mockImplementation((data: any) => {
            if (data?.subject === "SPLICE.reportScoreAndState")
                posted.push(data);
            if (data?.subject === "SPLICE.getState") requests.push(data);
        });
        const reporter = worker.setStateReporter.mock.calls.at(-1)![0] as (
            r: unknown,
        ) => Promise<void>;
        await reporter({
            score: 0.5,
            state: { coreKind: "cells", state: "s" },
        });
        // The reporter holds a report until the source's cid is known
        // (cidStamper), which `await reporter(...)` doesn't wait for.
        await vi.waitFor(() => expect(posted).toHaveLength(1));
        expect(posted[0].state).toEqual({
            coreKind: "cells",
            state: "s",
            cid: await cidFromText("<p>a</p>"),
        });
    });
});
