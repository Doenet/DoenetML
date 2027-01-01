// @vitest-environment jsdom
/**
 * Saved work and a host slow to answer `SPLICE.getState` (#5943): the
 * document starts clean, and what it reports must not replace the work the
 * host has yet to read. The host here keeps a store, writes each report to
 * it, and reads it only when it answers.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { cidFromText } from "@doenet/utils";
import { createDoenetStore } from "../src/state/store";
import { terminateWorker } from "../src/state/instance";
import { DoenetMLWithStore } from "../src/DoenetML";
import { GET_STATE_HOLD_MS } from "../src/host";
import { coreThunks } from "../src/state/redux-slices/core/thunks";
import { DEFAULT_FLUSH_TIMEOUT_MS } from "../../doenetml-iframe/src/viewer-lifecycle-manager";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const SOURCE = "<p>a</p>";
const DELAYS = [0, 500, 2000, 12000];
type Work = { coreState: string; cid?: string };

/** A worker that reports a document as it loads, as the cells worker does
 * soon after: the state it was given, or a blank one. */
function fakeWorker() {
    let report: ((r: unknown) => void) | undefined;
    let work = "blank";
    let restore = "none";
    const send = () => report?.({ score: 0, state: { coreState: work } });
    return {
        setSource: vi.fn(async () => {}),
        initialize: vi.fn(async ({ initialState }: any) => {
            work = initialState?.coreState ?? "blank";
            restore = initialState ? "restored" : "none";
        }),
        setStateReporter: vi.fn((r: any) => {
            report = r;
        }),
        setPendingStateReporter: vi.fn(),
        setEventSender: vi.fn(),
        setSolutionViewRequester: vi.fn(),
        returnDast: vi.fn(async () => {
            setTimeout(send, 200);
            return {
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
                errors: [],
            };
        }),
        generatedVariant: vi.fn(async () => null),
        variant: vi.fn(async () => null),
        diagnostics: vi.fn(async () => []),
        documentStructure: vi.fn(async () => null),
        setCoreType: vi.fn(),
        handleVisibilityChange: vi.fn(async () => {}),
        flushState: vi.fn(async () => true),
        stateRestore: vi.fn(async () => restore),
        // As the cells worker's: what it has not reported goes out.
        terminate: vi.fn(async () => send()),
        dispatchAction: vi.fn(async ({ actionName, args }: any) => {
            if (actionName === "updateValue") {
                work += `+${args.text}`;
                send();
            }
            return { payload: {} };
        }),
    };
}

/** What the host stores, by activity, and what it was sent. */
let stored: Record<string, Work | null>;
let reports: { activity: string; work: string }[];
/** How long the host takes to answer; `null`, it never does. */
let delay: number | null;
let cleanups: (() => Promise<void>)[] = [];

beforeEach(() => {
    vi.useFakeTimers();
    const { subtle } = globalThis.crypto;
    const digest = subtle.digest.bind(subtle);
    vi.spyOn(subtle, "digest").mockImplementation((...args) => {
        const hash = digest(...args);
        hashing.add(hash);
        const done = () => void hashing.delete(hash);
        hash.then(done, done);
        return hash;
    });
    stored = {};
    reports = [];
    delay = 0;
    vi.spyOn(window, "postMessage").mockImplementation((data: any) => {
        if (data?.subject === "SPLICE.reportScoreAndState") {
            reports.push({
                activity: data.activity_id,
                work: data.state.coreState,
            });
            stored[data.activity_id] = data.state;
        }
        if (data?.subject === "SPLICE.getState" && delay !== null) {
            setTimeout(() => {
                window.dispatchEvent(
                    new MessageEvent("message", {
                        data: {
                            subject: "SPLICE.getState.response",
                            message_id: data.message_id,
                            state: stored[data.activity_id] ?? null,
                        },
                        origin: window.location.origin,
                    }),
                );
            }, delay);
        }
    });
});
afterEach(async () => {
    for (const c of cleanups.splice(0)) await c();
    vi.useRealTimers();
    vi.restoreAllMocks();
});

/** The hashes under way: a load hashes its source, which no timer drives,
 * so the clock waits for it. */
const hashing = new Set<Promise<unknown>>();
const realImmediate = globalThis.setImmediate;
const STEP = 250;
/** Let `ms` go by. */
async function pass(ms: number) {
    for (let left = ms; left > 0; left -= STEP) {
        await act(async () => {
            await vi.advanceTimersByTimeAsync(Math.min(left, STEP));
            do {
                await Promise.all(hashing);
                // What the hash was waited for, which may hash again.
                await new Promise<void>((r) => realImmediate(r));
            } while (hashing.size > 0);
        });
    }
}

async function save(activity: string, work = "saved") {
    stored[activity] = { coreState: work, cid: await cidFromText(SOURCE) };
}

async function open(activityId = "A", props: Record<string, unknown> = {}) {
    const store = createDoenetStore();
    const act_ = (actionName: string, args = {}) =>
        void store.dispatch(
            coreThunks.dispatchAction({
                component: "textInput",
                componentIdx: 0,
                actionName,
                args,
            } as any),
        );
    const worker = Object.assign(fakeWorker(), {
        type: (text: string) => act_("updateValue", { text }),
    });
    store.instance.worker = worker as any;
    store.instance.terminate = vi.fn();
    const root = createRoot(document.createElement("div"));
    const render = (more: Record<string, unknown> = {}) =>
        act(async () =>
            root.render(
                <DoenetMLWithStore
                    store={store}
                    doenetML={SOURCE}
                    activityId={activityId}
                    docId="doc"
                    flags={{ allowLoadState: true, allowSaveState: true }}
                    {...props}
                    {...more}
                />,
            ),
        );
    await render();
    // The hash of the source is not a timer's.
    await vi.waitFor(() => expect(worker.returnDast).toHaveBeenCalled());
    let gone = false;
    const leave = async () => {
        if (gone) return;
        gone = true;
        await act(async () => root.unmount());
        await act(async () => terminateWorker(store.instance));
    };
    cleanups.push(leave);
    return { worker, store, render, leave, send: act_ };
}

describe("saved work and a host slow to answer", () => {
    for (const ms of DELAYS) {
        const inTime = ms < GET_STATE_HOLD_MS;

        it(`keeps the saved work when the answer takes ${ms} ms`, async () => {
            await save("A");
            delay = ms;
            await open();
            await pass(20_000);
            expect(stored.A?.coreState).toBe("saved");
            expect(reports.map((r) => r.work)).toEqual(["saved"]);
        });

        it(`reports a new student who only opens the document, answered null after ${ms} ms`, async () => {
            delay = ms;
            await open();
            await pass(Math.max(ms, 200) + 50);
            expect(reports[0]).toEqual({ activity: "A", work: "blank" });
        });

        it(`keeps what a new student types before a null that takes ${ms} ms`, async () => {
            delay = ms;
            const { worker } = await open();
            worker.type("x");
            await pass(20_000);
            expect(stored.A?.coreState).toBe("blank+x");
        });

        it(`${inTime ? "keeps" : "can't keep"} the saved work when a student types before an answer that takes ${ms} ms`, async () => {
            await save("A");
            delay = ms;
            const { worker } = await open();
            if (ms > 0) worker.type("x");
            await pass(20_000);
            // An answer later than the hold can lose the saved work once the
            // student has done something, as the issue's decision accepts.
            expect(stored.A?.coreState).toBe(inTime ? "saved" : "blank+x");
        });
    }

    it("reports after the hold when no answer comes, and the newest only", async () => {
        delay = null;
        const { worker } = await open();
        await pass(1000);
        worker.type("x");
        await pass(GET_STATE_HOLD_MS - 1500);
        expect(reports).toEqual([]);
        await pass(1000);
        expect(reports).toEqual([{ activity: "A", work: "blank+x" }]);
        worker.type("y");
        expect(stored.A?.coreState).toBe("blank+x+y");
    });

    it("holds each of two documents on a page by its own answer", async () => {
        await save("A");
        delay = 2000;
        const a = await open("A");
        const b = await open("B");
        a.worker.type("x");
        b.worker.type("y");
        await pass(1500);
        expect(reports).toEqual([]);
        await pass(20_000);
        expect(stored.A?.coreState).toBe("saved");
        expect(stored.B?.coreState).toBe("blank+y");
    });

    it("keeps the saved work through a reload during the hold", async () => {
        await save("A");
        delay = 2000;
        const first = await open();
        first.worker.type("x");
        await pass(500);
        window.dispatchEvent(new Event("pagehide"));
        await first.leave();
        expect(reports).toEqual([]);
        await open();
        await pass(20_000);
        expect(stored.A?.coreState).toBe("saved");
    });

    it("sends nothing of the last document when another attempt is asked for during the hold", async () => {
        await save("A");
        delay = 2000;
        const { worker, render } = await open();
        await pass(1000);
        worker.type("x");
        await render({ attemptNumber: 2 });
        // The first attempt's answer comes, for a request no longer open.
        await pass(1500);
        expect(reports).toEqual([]);
        await pass(20_000);
        expect(stored.A?.coreState).toBe("saved");
    });

    it("holds until the restored document has loaded", async () => {
        await save("A");
        delay = 500;
        const { worker } = await open();
        const load = worker.returnDast.getMockImplementation()!;
        worker.returnDast.mockImplementation(async () => {
            await new Promise((r) => setTimeout(r, 15_000));
            return load();
        });
        await pass(14_000);
        expect(worker.initialize).toHaveBeenCalledTimes(2);
        expect(reports).toEqual([]);
        await pass(5000);
        expect(reports).toEqual([{ activity: "A", work: "saved" }]);
        worker.type("x");
        expect(stored.A?.coreState).toBe("saved+x");
    });

    it("restores an answer that comes after the hold, for a host that read its store in time", async () => {
        await save("A");
        delay = null;
        const { worker } = await open();
        const asked = (window.postMessage as any).mock.calls.find(
            ([m]: any[]) => m.subject === "SPLICE.getState",
        )[0];
        const read = stored.A;
        await pass(12_000);
        worker.type("x");
        expect(reports).toEqual([{ activity: "A", work: "blank+x" }]);
        window.dispatchEvent(
            new MessageEvent("message", {
                data: {
                    subject: "SPLICE.getState.response",
                    message_id: asked.message_id,
                    state: read,
                },
                origin: window.location.origin,
            }),
        );
        await pass(2000);
        expect(worker.initialize).toHaveBeenCalledTimes(2);
        expect(stored.A?.coreState).toBe("saved");
    });

    it("reports nothing after the hold until the reader does something", async () => {
        delay = null;
        const { worker, send, store } = await open();
        await pass(GET_STATE_HOLD_MS + 2000);
        // What a document sends with no reader's doing.
        send("recordVisibilityChange");
        send("recordVideoReady");
        send("advanceAnimation");
        send("focusChanged");
        // A flush is answered, with nothing to save.
        window.dispatchEvent(
            new MessageEvent("message", {
                data: { subject: "SPLICE.flushState", message_id: "f" },
                origin: window.location.origin,
            }),
        );
        await pass(250);
        const answers = (window.postMessage as any).mock.calls
            .map(([m]: any[]) => m)
            .filter((m: any) => m.subject === "SPLICE.flushState.response");
        expect(answers).toMatchObject([{ message_id: "f", success: true }]);
        window.dispatchEvent(new Event("pagehide"));
        expect(reports).toEqual([]);

        worker.type("x");
        expect(reports).toEqual([{ activity: "A", work: "blank+x" }]);
        expect(store.instance.stateSaveHold).toBeUndefined();
    });

    it("counts what was done in the document on screen, not in one before it", async () => {
        delay = null;
        const { worker, render } = await open();
        await pass(1000);
        worker.type("x");
        await render({ attemptNumber: 2 });
        await pass(GET_STATE_HOLD_MS + 2000);
        expect(reports).toEqual([]);
        worker.type("y");
        expect(reports.length).toBe(1);
    });

    it("answers a flush asked for before another attempt once that one's answer is in", async () => {
        await save("A");
        delay = 2000;
        const { render } = await open();
        await pass(500);
        window.dispatchEvent(
            new MessageEvent("message", {
                data: { subject: "SPLICE.flushState", message_id: "f" },
                origin: window.location.origin,
            }),
        );
        const acknowledged = () =>
            (window.postMessage as any).mock.calls.some(
                ([m]: any[]) => m.subject === "SPLICE.flushState.response",
            );
        await render({ attemptNumber: 2 });
        // The first attempt's answer would have come by now.
        await pass(1750);
        expect(acknowledged()).toBe(false);
        await pass(1000);
        expect(acknowledged()).toBe(true);
    });

    it("is not parked before it can acknowledge a flush", () => {
        // A viewer scrolled away while its host says nothing.
        expect(DEFAULT_FLUSH_TIMEOUT_MS).toBeGreaterThan(
            GET_STATE_HOLD_MS + 1000,
        );
    });

    it("holds nothing when the host isn't asked", async () => {
        const { store } = await open("A", { initialState: null });
        expect(store.instance.stateSaveHold).toBeUndefined();
        await pass(300);
        expect(reports).toEqual([{ activity: "A", work: "blank" }]);
    });
});
