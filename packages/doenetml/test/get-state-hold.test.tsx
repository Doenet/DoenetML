// @vitest-environment jsdom
/**
 * Saved work and a host slow to answer `SPLICE.getState` (#5943): the
 * document starts clean and can't be changed until the host has answered or
 * the reader starts without the work, and it must not replace the work the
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
import { coreThunks } from "../src/state/redux-slices/core/thunks";
import { SAVED_WORK_MESSAGE_MS } from "../src/viewer/waiting-for-saved-work";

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
    const container = document.body.appendChild(document.createElement("div"));
    const root = createRoot(container);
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
        container.remove();
        await act(async () => terminateWorker(store.instance));
    };
    cleanups.push(leave);
    const button = () =>
        [...container.querySelectorAll("button")].find(
            (b) => b.textContent === "Start without saved work",
        );
    const start = () => act(async () => button()!.click());
    return {
        worker,
        store,
        render,
        leave,
        send: act_,
        container,
        button,
        start,
    };
}

/** Post a message to the viewers, as their host. */
function tell(data: Record<string, unknown>) {
    window.dispatchEvent(
        new MessageEvent("message", { data, origin: window.location.origin }),
    );
}
/** What the viewers posted on `subject`. */
const posted = (subject: string) =>
    (window.postMessage as any).mock.calls
        .map(([m]: any[]) => m)
        .filter((m: any) => m.subject === subject);

describe("saved work and a host slow to answer", () => {
    for (const ms of DELAYS) {
        it(`keeps the saved work when the answer takes ${ms} ms, whatever a student tries meanwhile`, async () => {
            await save("A");
            delay = ms;
            const { worker, button } = await open();
            if (ms > 0) worker.type("x");
            await pass(20_000);
            expect(worker.dispatchAction).not.toHaveBeenCalled();
            expect(stored.A?.coreState).toBe("saved");
            expect(reports.map((r) => r.work)).toEqual(["saved"]);
            expect(button()).toBeUndefined();
            worker.type("y");
            expect(stored.A?.coreState).toBe("saved+y");
        });

        it(`starts a new student's document at a null that takes ${ms} ms`, async () => {
            delay = ms;
            const { worker, button } = await open();
            await pass(Math.max(ms, 200) + 50);
            expect(reports).toEqual([{ activity: "A", work: "blank" }]);
            expect(button()).toBeUndefined();
            worker.type("x");
            expect(stored.A?.coreState).toBe("blank+x");
        });
    }

    it("says so after five seconds, in the region of its own, and never frees the document by itself", async () => {
        delay = null;
        const { worker, container, button } = await open();
        await pass(SAVED_WORK_MESSAGE_MS - 1000);
        const region = container.querySelector("[role='status']")!;
        expect(region.textContent).toBe("");
        await pass(1500);
        expect(region.textContent).toBe(
            "Your saved work hasn't loaded yet. You can keep waiting, or start without it. If you start now, your earlier work may be replaced. Start without saved work",
        );
        expect(region.contains(button()!)).toBe(true);
        expect(document.activeElement).toBe(document.body);
        await pass(60_000);
        worker.type("x");
        expect(worker.dispatchAction).not.toHaveBeenCalled();
        expect(reports).toEqual([]);
    });

    it("starts without the saved work at the click, and ignores an answer that comes later", async () => {
        await save("A");
        delay = 12_000;
        const { worker, button, start, container } = await open();
        await pass(6000);
        await start();
        expect(button()).toBeUndefined();
        // The focus the button had is in the document.
        expect(document.activeElement).toBe(
            container.querySelector(".doenet-document"),
        );
        // A document nothing was done in says nothing (#5943).
        window.dispatchEvent(new Event("pagehide"));
        expect(reports).toEqual([]);
        expect(stored.A?.coreState).toBe("saved");

        worker.type("x");
        expect(reports).toEqual([{ activity: "A", work: "blank+x" }]);
        await pass(20_000);
        expect(worker.initialize).toHaveBeenCalledTimes(1);
        expect(stored.A?.coreState).toBe("blank+x");
    });

    it("keeps the saved work for a student who starts without it, does nothing and reloads", async () => {
        await save("A");
        delay = 12_000;
        const first = await open();
        await pass(6000);
        await first.start();
        await first.leave();
        delay = 0;
        await open();
        await pass(2000);
        expect(reports.map((r) => r.work)).toEqual(["saved"]);
    });

    it("says nothing of replacing where the viewer saves nothing", async () => {
        delay = null;
        const { worker, container, start } = await open("A", {
            flags: { allowLoadState: true, allowSaveState: false },
        });
        await pass(6000);
        expect(container.querySelector("[role='status']")!.textContent).toBe(
            "Your saved work hasn't loaded yet. You can keep waiting, or start without it. Start without saved work",
        );
        worker.type("x");
        expect(worker.dispatchAction).not.toHaveBeenCalled();
        await start();
        worker.type("x");
        expect(worker.dispatchAction).toHaveBeenCalledTimes(1);
    });

    it("ends the wait at an error the reader is told of", async () => {
        delay = null;
        const { container, button } = await open();
        await pass(6000);
        await act(async () =>
            tell({
                subject: "SPLICE.getState.response",
                error: { code: 500, message: "no disk" },
            }),
        );
        expect(button()).toBeUndefined();
        expect(
            container.querySelector("[role='status']")!.textContent,
        ).toContain("no disk");
    });

    it("says at once that work saved for another version can't be loaded, and keeps it until the click", async () => {
        stored.A = { coreState: "old", cid: "another source" };
        const { worker, container, start } = await open();
        await pass(500);
        const text =
            "Your saved work could not be loaded. It belongs to another version of this activity. If you start now, your earlier work may be replaced. Start without saved work";
        const region = container.querySelector("[role='status']")!;
        expect(region.textContent).toBe(text);
        await pass(6000);
        expect(region.textContent).toBe(text);
        worker.type("x");
        expect(stored.A?.coreState).toBe("old");
        await start();
        worker.type("x");
        expect(stored.A?.coreState).toBe("blank+x");
    });

    it("holds each of two documents on a page by its own answer", async () => {
        await save("A");
        delay = 12_000;
        const a = await open("A");
        const b = await open("B");
        await pass(6000);
        await b.start();
        expect(a.button()).toBeDefined();
        a.worker.type("x");
        b.worker.type("y");
        await pass(20_000);
        expect(stored.A?.coreState).toBe("saved");
        expect(stored.B?.coreState).toBe("blank+y");
    });

    it("keeps the saved work through a reload during the wait", async () => {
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

    it("waits anew for another attempt asked for during the wait, or after the click", async () => {
        await save("A");
        delay = 2000;
        const { worker, render, start, button } = await open();
        await pass(1000);
        await render({ attemptNumber: 2 });
        // The first attempt's answer comes, for a request no longer open.
        await pass(1500);
        worker.type("x");
        expect(worker.dispatchAction).not.toHaveBeenCalled();
        expect(reports).toEqual([]);
        await pass(20_000);
        expect(stored.A?.coreState).toBe("saved");

        delay = null;
        await render({ attemptNumber: 3 });
        await pass(6000);
        await start();
        await render({ attemptNumber: 4 });
        worker.type("x");
        expect(worker.dispatchAction).not.toHaveBeenCalled();
        expect(button()).toBeUndefined();
        await pass(6000);
        expect(button()).toBeDefined();
    });

    it("holds the reports until the restored document has loaded", async () => {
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

    it("isn't replaced by a second answerer's work once the reader has worked", async () => {
        const { worker } = await open();
        await pass(1000);
        worker.type("x");
        const [asked] = posted("SPLICE.getState");
        await act(async () =>
            tell({
                subject: "SPLICE.getState.response",
                message_id: asked.message_id,
                state: {
                    coreState: "other",
                    cid: await cidFromText(SOURCE),
                },
            }),
        );
        await pass(1000);
        expect(worker.initialize).toHaveBeenCalledTimes(1);
        expect(stored.A?.coreState).toBe("blank+x");
    });

    // The coordinator's answer on a page set to have no server for saved work
    // (`data-no-backend`).
    const noBackend = async () => {
        const [asked] = posted("SPLICE.getState");
        await act(async () =>
            tell({
                subject: "SPLICE.getState.response",
                message_id: asked.message_id,
                state: null,
                no_backend: true,
            }),
        );
    };

    it("starts at once, with no message, on a page that says it has no server", async () => {
        delay = null;
        const { worker, container, button } = await open();
        await noBackend();
        await pass(6000);
        expect(button()).toBeUndefined();
        expect(container.textContent).not.toContain("saved work");
        // Nothing is reported for a document no one has touched.
        window.dispatchEvent(new Event("pagehide"));
        expect(reports).toEqual([]);
        worker.type("x");
        expect(reports).toEqual([{ activity: "A", work: "blank+x" }]);
    });

    it("restores the work of a server that answers on such a page all the same", async () => {
        await save("A");
        delay = 2000;
        const { worker } = await open();
        await noBackend();
        await pass(1000);
        expect(reports).toEqual([]);
        await pass(6000);
        expect(worker.initialize).toHaveBeenCalledTimes(2);
        expect(reports).toEqual([{ activity: "A", work: "saved" }]);
        worker.type("x");
        expect(stored.A?.coreState).toBe("saved+x");
    });

    it("reports nothing after the click until the reader does something", async () => {
        delay = null;
        const { worker, send, store, start } = await open();
        await pass(6000);
        await start();
        // What a document sends with no reader's doing.
        send("recordVisibilityChange");
        send("recordVideoReady");
        send("advanceAnimation");
        send("focusChanged");
        // A flush is answered, with nothing to save.
        tell({ subject: "SPLICE.flushState", message_id: "f" });
        await pass(250);
        expect(posted("SPLICE.flushState.response")).toMatchObject([
            { message_id: "f", success: true },
        ]);
        window.dispatchEvent(new Event("pagehide"));
        expect(reports).toEqual([]);

        worker.type("x");
        expect(reports).toEqual([{ activity: "A", work: "blank+x" }]);
        expect(store.instance.stateSaveHold).toBeUndefined();
    });

    it("runs no animation while it waits, but tells the core what is in view", async () => {
        delay = 2000;
        const { worker, send } = await open();
        send("advanceAnimation");
        expect(worker.dispatchAction).not.toHaveBeenCalled();
        send("recordVisibilityChange");
        expect(worker.dispatchAction).toHaveBeenCalledTimes(1);
        await pass(3000);
        send("advanceAnimation");
        expect(worker.dispatchAction).toHaveBeenCalledTimes(2);
    });

    it("answers a flush at once while it waits, having nothing to save", async () => {
        delay = null;
        const { worker } = await open();
        tell({ subject: "SPLICE.flushState", message_id: "f" });
        await pass(1);
        expect(posted("SPLICE.flushState.response")).toMatchObject([
            { message_id: "f", success: true, hadState: false },
        ]);
        expect(worker.flushState).not.toHaveBeenCalled();
        expect(reports).toEqual([]);
    });

    it("submits nothing for a host that asks while it waits", async () => {
        delay = null;
        const { worker } = await open();
        tell({ subject: "SPLICE.submitAllAnswers", message_id: "s" });
        await pass(1);
        expect(posted("SPLICE.submitAllAnswers.response")).toMatchObject([
            { success: false },
        ]);
        expect(worker.dispatchAction).not.toHaveBeenCalled();
    });

    it("waits for nothing when the host isn't asked", async () => {
        const { store, worker, button } = await open("A", {
            initialState: null,
        });
        expect(store.instance.stateSaveHold).toBeUndefined();
        worker.type("x");
        expect(worker.dispatchAction).toHaveBeenCalledTimes(1);
        await pass(6000);
        expect(reports.at(-1)).toEqual({ activity: "A", work: "blank+x" });
        expect(button()).toBeUndefined();
    });
});
