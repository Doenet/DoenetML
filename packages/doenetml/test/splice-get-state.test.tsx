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
import {
    endAskingHold,
    GET_STATE_HOLD_MS,
    noteReaderAction,
} from "../src/host";
import { cidFromText } from "@doenet/utils";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

function fakeWorker() {
    return {
        setSource: vi.fn(async () => {}),
        initialize: vi.fn(async (_: any) => {}),
        setStateReporter: vi.fn(),
        setEventSender: vi.fn(),
        setSolutionViewRequester: vi.fn(),
        // A document, whose frame holds the notice's region.
        returnDast: vi.fn(async () => ({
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
        })),
        generatedVariant: vi.fn(async () => null),
        variant: vi.fn(async () => null),
        diagnostics: vi.fn(async () => []),
        documentStructure: vi.fn(async () => null),
        setCoreType: vi.fn(),
        setPendingStateReporter: vi.fn(),
        flushState: vi.fn(async () => true),
        stateRestore: vi.fn(async (): Promise<string> => "none"),
    };
}

/** Render `DoenetML` with `props`, and give the `SPLICE.getState`
 * requests it posts. */
async function mount(
    props: Record<string, unknown>,
    setUp?: (worker: ReturnType<typeof fakeWorker>) => void,
    hooks: {
        /** Called with each post as it is made, as a host that answers at
         * once would see it. */
        onPost?: (data: any) => void;
    } = {},
) {
    const store = createDoenetStore();
    const worker = fakeWorker();
    setUp?.(worker);
    store.instance.worker = worker as any;
    // jsdom delivers no message posted to the origin "/", so the posts are
    // read where they are made.
    const requests: any[] = [];
    // And what else goes to the host.
    const posted: any[] = [];
    const post = vi
        .spyOn(window, "postMessage")
        .mockImplementation((data: any) => {
            if (data?.subject === "SPLICE.getState") requests.push(data);
            else posted.push(data);
            hooks.onPost?.(data);
        });
    const container = document.createElement("div");
    const root = createRoot(container);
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
    return { worker, requests, posted, container, root, store };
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

/** End the hold for the answer, as one that nothing is saved does (#5943). */
async function holdRunsOut(store: ReturnType<typeof createDoenetStore>) {
    expect(store.instance.stateSaveHold?.reason).toBe("asking");
    await act(async () => endAskingHold(store.instance));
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

    it("boots on the worker it has when a host answers before the first boot is through", async () => {
        // Ported from overlappingInitialization's case: the first boot's
        // initialize is still running when the answer comes.
        let release!: () => void;
        const { worker, requests, store } = await mount(
            { flags: { allowLoadState: true } },
            (w) => {
                w.initialize.mockImplementationOnce(
                    () => new Promise<void>((r) => (release = r)),
                );
            },
        );
        await vi.waitFor(() => expect(requests).toHaveLength(1));
        expect(worker.returnDast).not.toHaveBeenCalled();
        await answer({ message_id: requests[0].message_id, state: saved });
        await vi.waitFor(() =>
            expect(worker.initialize).toHaveBeenCalledTimes(2),
        );
        await act(async () => release());
        await vi.waitFor(() => expect(worker.returnDast).toHaveBeenCalled());
        // One worker throughout, and the document is the restored one.
        expect(store.instance.worker).toBe(worker);
        expect(worker.initialize.mock.calls[1][0].initialState).toEqual(saved);
        expect(worker.returnDast).toHaveBeenCalledTimes(1);
    });

    it("isn't asked without allowLoadState, or with an initialState", async () => {
        for (const props of [
            {},
            { flags: { allowLoadState: true }, initialState: saved },
            { flags: { allowLoadState: true }, initialState: null },
        ]) {
            const { requests } = await mount(props);
            await new Promise((r) => setTimeout(r, 20));
            expect(requests, JSON.stringify(props)).toHaveLength(0);
        }
    });

    // A document kept only in the browser once hid the host's saved work
    // from a second device: the host is asked whatever else it passes.
    it("is asked of a host that still passes the removed allowLocalState", async () => {
        const { requests } = await mount({
            flags: { allowLoadState: true, allowLocalState: true } as Record<
                string,
                boolean
            >,
        });
        await vi.waitFor(() => expect(requests).toHaveLength(1));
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

/**
 * A restore that fails holds the saves (#2759), as `DocViewer`'s
 * `failedRestoreHold` spec has it: the host's error is a notice beside the
 * document, and nothing is reported over the saved work it could not hand
 * back until the reader replaces it, a later answer restores it, or the
 * document is rebuilt.
 */
describe("a failed restore", () => {
    const HELD = "nothing you do here is saved";
    const REPLACE = "Replace saved work with this";

    async function mountAnswered(
        error: unknown,
        { flags = {}, quote = true }: { flags?: object; quote?: boolean } = {},
    ) {
        const mounted = await mount({
            flags: { allowLoadState: true, ...flags },
        });
        await vi.waitFor(() => expect(mounted.requests).toHaveLength(1));
        await answer({
            ...(quote ? { message_id: mounted.requests[0].message_id } : {}),
            error,
        });
        return mounted;
    }

    function reporters(worker: ReturnType<typeof fakeWorker>) {
        return {
            report: worker.setStateReporter.mock.calls.at(-1)![0] as (
                r: unknown,
            ) => void,
            mirror: (worker.setPendingStateReporter.mock.calls as any[]).at(
                -1,
            )![0] as (r: unknown) => void,
        };
    }

    const reports = (posted: any[]) =>
        posted.filter((m) => m.subject === "SPLICE.reportScoreAndState");

    function replaceButton(container: HTMLElement) {
        return [...container.querySelectorAll("button")].find(
            (b) => b.textContent === REPLACE,
        );
    }

    it("reports nothing after a host error until the reader replaces the saved work", async () => {
        const { worker, posted, container } = await mountAnswered({
            code: 500,
            message: "Server error loading page state.",
        });
        const notice = container.querySelector("[role='status']")!;
        // `DoenetViewer`'s one region, inside the viewer's frame.
        expect(container.querySelectorAll("[role='status']")).toHaveLength(1);
        expect(notice.closest(".doenet-viewer")).not.toBeNull();
        expect(notice.textContent).toContain(
            "Your saved work could not be loaded. Server error loading page state.",
        );
        expect(notice.textContent).toContain(HELD);

        const { report, mirror } = reporters(worker);
        report({ score: 0, state: { coreState: "fresh work" } });
        mirror({ score: 0, state: { coreState: "fresh work, held" } });
        expect(reports(posted)).toHaveLength(0);

        // A flush the host asks for is still answered, and sends nothing.
        await act(async () => {
            window.dispatchEvent(
                new MessageEvent("message", {
                    data: { subject: "SPLICE.flushState", message_id: "f" },
                    origin: window.location.origin,
                }),
            );
        });
        await vi.waitFor(() =>
            expect(
                posted.find((m) => m.subject === "SPLICE.flushState.response"),
            ).toMatchObject({ message_id: "f", success: true }),
        );
        // A page hide, nothing either.
        window.dispatchEvent(new Event("pagehide"));
        expect(reports(posted)).toHaveLength(0);

        // The reader's choice: what they did meanwhile is saved at once.
        worker.flushState.mockClear();
        await act(async () => replaceButton(container)!.click());
        expect(reports(posted).map((m) => m.state.coreState)).toEqual([
            "fresh work, held",
        ]);
        expect(worker.flushState).toHaveBeenCalledTimes(1);
        expect(notice.textContent).toBe("");

        // And saving goes on as usual.
        report({ score: 0, state: { coreState: "later work" } });
        expect(reports(posted).at(-1).state.coreState).toBe("later work");
    });

    it("lets a later usable answer end the hold", async () => {
        const { worker, requests, posted, container } = await mountAnswered({
            code: 500,
            message: "storage hiccup",
        });
        expect(container.textContent).toContain("storage hiccup");
        await answer({ message_id: requests[0].message_id, state: saved });
        await vi.waitFor(() =>
            expect(worker.initialize).toHaveBeenCalledTimes(2),
        );
        expect(container.textContent).not.toContain("storage hiccup");
        expect(replaceButton(container)).toBeUndefined();
        reporters(worker).report({ score: 1, state: { coreState: "more" } });
        expect(reports(posted)).toHaveLength(1);
    });

    it("holds on an error that quotes no message_id", async () => {
        const { worker, posted, container } = await mountAnswered(
            { code: 500, message: "unaddressed" },
            { quote: false },
        );
        expect(container.textContent).toContain("unaddressed");
        expect(replaceButton(container)).toBeDefined();
        reporters(worker).report({ score: 0, state: {} });
        expect(reports(posted)).toHaveLength(0);
    });

    it("does not hold on a platform's code, even one carrying a message, nor on an error with no text", async () => {
        vi.spyOn(console, "log").mockImplementation(() => {});
        vi.spyOn(console, "warn").mockImplementation(() => {});
        for (const error of [
            { code: "unauthorized", message: "not a SPLICE host" },
            { code: 500 },
        ]) {
            const { worker, posted, container, store } =
                await mountAnswered(error);
            expect(
                container.querySelector("[role='status']")!.textContent,
            ).toBe("");
            await holdRunsOut(store);
            reporters(worker).report({ score: 0, state: {} });
            expect(reports(posted), JSON.stringify(error)).toHaveLength(1);
            for (const c of cleanups.splice(0)) await c();
        }
        vi.restoreAllMocks();
    });

    it("offers no hold when the viewer saves no state", async () => {
        const { container } = await mountAnswered(
            { code: 500, message: "Server error" },
            { flags: { allowSaveState: false } },
        );
        expect(container.textContent).toContain("Server error");
        expect(container.textContent).not.toContain(HELD);
        expect(replaceButton(container)).toBeUndefined();
    });

    it("ends the notice and the hold when the document is rebuilt", async () => {
        const { worker, requests, posted, container, root, store } =
            await mountAnswered({ code: 500, message: "Server error" });
        expect(container.textContent).toContain("Server error");
        await act(async () => {
            root.render(
                <DoenetMLWithStore
                    store={store}
                    doenetML="<p>b</p>"
                    activityId="act"
                    docId="doc"
                    flags={{ allowLoadState: true }}
                />,
            );
        });
        await vi.waitFor(() => expect(requests).toHaveLength(2));
        expect(container.textContent).not.toContain("Server error");
        await vi.waitFor(() =>
            expect(worker.setStateReporter.mock.calls.length).toBeGreaterThan(
                1,
            ),
        );
        await holdRunsOut(store);
        reporters(worker).report({ score: 0, state: {} });
        expect(reports(posted)).toHaveLength(1);
    });

    describe("of saved work the core can't restore (#1944)", () => {
        const OLDER = { coreState: "{}" };

        it("tells of it, and holds the reports until the reader replaces it", async () => {
            const { worker, posted, container } = await mount(
                { flags: { allowLoadState: true }, initialState: OLDER },
                (w) => w.stateRestore.mockResolvedValue("otherCore"),
            );
            await vi.waitFor(() =>
                expect(container.textContent).toContain(
                    "saved by an earlier version of Doenet",
                ),
            );
            expect(container.textContent).toContain(HELD);
            const { report } = reporters(worker);
            report({ score: 0, state: { coreState: "fresh work" } });
            expect(reports(posted)).toHaveLength(0);

            await act(async () => replaceButton(container)!.click());
            expect(reports(posted).map((m) => m.state.coreState)).toEqual([
                "fresh work",
            ]);
            expect(container.textContent).not.toContain("earlier version");
        });

        it("tells of it with no hold when the viewer saves no state", async () => {
            const { container } = await mount(
                {
                    flags: { allowLoadState: true, allowSaveState: false },
                    initialState: OLDER,
                },
                (w) => w.stateRestore.mockResolvedValue("earlierRelease"),
            );
            await vi.waitFor(() =>
                expect(container.textContent).toContain(
                    "saved by an earlier version of Doenet",
                ),
            );
            expect(container.textContent).not.toContain(HELD);
        });

        it("holds the reports for a state the core could not restore, known once it has loaded (ADR 0148)", async () => {
            const { worker, posted, container } = await mount(
                { flags: { allowLoadState: true }, initialState: saved },
                (w) => {
                    // As the worker: it says so only after the load.
                    let loaded = false;
                    const load = w.returnDast.getMockImplementation()!;
                    w.returnDast.mockImplementation(async () => {
                        loaded = true;
                        return load();
                    });
                    w.stateRestore.mockImplementation(async () =>
                        loaded ? "unrestorable" : "restored",
                    );
                },
            );
            await vi.waitFor(() =>
                expect(container.textContent).toContain(HELD),
            );
            expect(container.textContent).toContain(
                "Your saved work could not be loaded.",
            );
            expect(container.textContent).not.toContain("earlier version");
            const { report } = reporters(worker);
            report({ score: 0, state: { coreState: "fresh work" } });
            expect(reports(posted)).toHaveLength(0);

            await act(async () => replaceButton(container)!.click());
            expect(reports(posted).map((m) => m.state.coreState)).toEqual([
                "fresh work",
            ]);
            expect(container.textContent).not.toContain(HELD);
        });

        it("doesn't say an earlier version saved work it can't tell of", async () => {
            for (const restore of ["otherRelease", "malformed"]) {
                const { worker, posted, container } = await mount(
                    { flags: { allowLoadState: true }, initialState: saved },
                    (w) => w.stateRestore.mockResolvedValue(restore),
                );
                await vi.waitFor(() =>
                    expect(container.textContent, restore).toContain(
                        "This activity has started fresh.",
                    ),
                );
                expect(container.textContent).not.toContain("earlier version");
                expect(container.textContent).toContain(HELD);
                reporters(worker).report({ score: 0, state: {} });
                expect(reports(posted), restore).toHaveLength(0);
                for (const c of cleanups.splice(0)) await c();
            }
        });

        it("holds the first report of a document whose state the core refuses as it loads", async () => {
            const { posted, container, store } = await mount(
                { flags: { allowLoadState: true }, initialState: saved },
                (w) => {
                    // Accepted until the document loads; the fresh one's
                    // report comes right behind the load's answer.
                    w.stateRestore.mockResolvedValue("restored");
                    const load = w.returnDast.getMockImplementation()!;
                    w.returnDast.mockImplementation(async () => {
                        w.stateRestore.mockResolvedValue("unrestorable");
                        const root = await load();
                        queueMicrotask(() =>
                            reporters(w).report({
                                score: 0,
                                state: { coreState: "fresh work" },
                            }),
                        );
                        return root;
                    });
                },
            );
            await vi.waitFor(() =>
                expect(container.textContent).toContain(
                    "This activity has started fresh.",
                ),
            );
            expect(container.textContent).toContain(HELD);
            expect(store.instance.stateSaveHold?.held).toBeDefined();
            expect(reports(posted)).toHaveLength(0);
            await act(async () => replaceButton(container)!.click());
            expect(reports(posted).map((m) => m.state.coreState)).toEqual([
                "fresh work",
            ]);
        });

        it("doesn't for a state that is restored, nor for none", async () => {
            for (const restore of ["restored", "none"]) {
                const { worker, posted, container } = await mount(
                    { flags: { allowLoadState: true }, initialState: saved },
                    (w) => w.stateRestore.mockResolvedValue(restore),
                );
                expect(
                    container.querySelector("[role='status']")!.textContent,
                    restore,
                ).toBe("");
                reporters(worker).report({ score: 0, state: {} });
                expect(reports(posted), restore).toHaveLength(1);
                for (const c of cleanups.splice(0)) await c();
            }
        });
    });
});

/**
 * Which answers to `SPLICE.getState` count, and what a late or stray one
 * may do, ported from `DoenetViewer`'s getStateError,
 * getStateFirstAnswerWins and lateStateError component specs
 * (`packages/doenetml-legacy/test/cypress/component`): a wrong call either loses
 * the reader's saved work or holds back what they do.
 */
describe("the answers a getState request heeds", () => {
    const notice = (container: HTMLElement) =>
        container.querySelector("[role='status']")?.textContent ?? "";
    const reports = (posted: any[]) =>
        posted.filter((m) => m.subject === "SPLICE.reportScoreAndState");
    const report = (worker: ReturnType<typeof fakeWorker>, state: string) =>
        (worker.setStateReporter.mock.calls.at(-1)![0] as (r: unknown) => void)(
            { score: 0, state: { coreState: state } },
        );

    async function asked(props: Record<string, unknown> = {}) {
        const mounted = await mount({
            flags: { allowLoadState: true },
            ...props,
        });
        await vi.waitFor(() => expect(mounted.requests).toHaveLength(1));
        return { ...mounted, id: mounted.requests[0].message_id };
    }

    it("never puts the notice on the page in the same commit as its region", async () => {
        // A live region a screen reader first meets with text already in
        // it is unreliably announced. A host that answers before the first
        // render, as an in-page store answering from memory does, would put
        // region and text on the page together but for the region's own
        // commit (`state-load-notice.tsx`). What a spec can see is the DOM:
        // no `role="status"` node is ever inserted already carrying text.
        // Read as each node is inserted: a MutationObserver reads it only
        // once its records are delivered, after every commit `act` runs.
        const inserted: string[] = [];
        const check = (node: unknown) => {
            if (!(node instanceof HTMLElement)) return;
            const regions = [
                ...(node.getAttribute("role") === "status" ? [node] : []),
                ...Array.from(node.querySelectorAll("[role='status']")),
            ];
            for (const region of regions) {
                const text = region.textContent?.trim();
                if (text) inserted.push(text);
            }
        };
        const { appendChild, insertBefore } = Node.prototype;
        const append = vi
            .spyOn(Node.prototype, "appendChild")
            .mockImplementation(function <T extends Node>(this: Node, node: T) {
                check(node);
                return appendChild.call(this, node) as T;
            });
        const insert = vi
            .spyOn(Node.prototype, "insertBefore")
            .mockImplementation(function <T extends Node>(
                this: Node,
                node: T,
                child: Node | null,
            ) {
                check(node);
                return insertBefore.call(this, node, child) as T;
            });
        cleanups.push(async () => {
            append.mockRestore();
            insert.mockRestore();
        });
        // Answered as the request is posted, so the error is in hand well
        // before the document is drawn.
        const { container } = await mount(
            { flags: { allowLoadState: true } },
            undefined,
            {
                onPost: (data) => {
                    if (data?.subject !== "SPLICE.getState") return;
                    window.dispatchEvent(
                        new MessageEvent("message", {
                            data: {
                                subject: "SPLICE.getState.response",
                                message_id: data.message_id,
                                error: {
                                    code: 500,
                                    message: "storage unavailable",
                                },
                            },
                            origin: window.location.origin,
                        }),
                    );
                },
            },
        );
        // The notice does arrive; the check below is worth something only
        // if it did.
        await vi.waitFor(() =>
            expect(notice(container)).toContain("storage unavailable"),
        );
        expect(inserted, JSON.stringify(inserted)).toEqual([]);
    });

    it("shows both failures when the host answers before the boot gives up", async () => {
        // DoenetViewer.lateStateError, "shows both failures" (#1741, defect
        // 2), without its retry (#1712: none): the host says why it can't
        // give the saved work, then the core can't be started (a handshake
        // that fails, whose error is the pane's message). That message takes
        // the pane, and the host's words stay, beneath it.
        const { container } = await mount(
            { flags: { allowLoadState: true } },
            (worker) => {
                worker.initialize.mockRejectedValue(new Error("no core"));
            },
            {
                onPost: (data) => {
                    if (data?.subject !== "SPLICE.getState") return;
                    window.dispatchEvent(
                        new MessageEvent("message", {
                            data: {
                                subject: "SPLICE.getState.response",
                                message_id: data.message_id,
                                error: {
                                    code: 500,
                                    message: "storage unavailable",
                                },
                            },
                            origin: window.location.origin,
                        }),
                    );
                },
            },
        );
        await vi.waitFor(() =>
            expect(
                container.querySelector("[role='alert']")?.textContent,
            ).toContain("no core"),
        );
        await vi.waitFor(() =>
            expect(
                container.querySelector("[role='alert']")?.textContent,
            ).toContain("storage unavailable"),
        );
        // Still the one region, now in the pane.
        expect(container.querySelectorAll("[role='status']")).toHaveLength(1);
    });

    it("surfaces an error whose message_id is an explicit null", async () => {
        const { container } = await asked();
        await answer({
            message_id: null,
            error: { code: 500, message: "explicit null" },
        });
        expect(notice(container)).toContain("explicit null");
    });

    it("ignores an error that quotes a different request", async () => {
        const { worker, posted, container, store } = await asked();
        await answer({
            message_id: "another request",
            error: { code: 500, message: "not mine" },
        });
        expect(notice(container)).not.toContain("not mine");
        await holdRunsOut(store);
        report(worker, "work");
        expect(reports(posted)).toHaveLength(1);
    });

    it("ignores state that carries no message_id, and goes on listening", async () => {
        const { worker, id } = await asked();
        await answer({ state: saved });
        expect(worker.initialize).toHaveBeenCalledTimes(1);
        await answer({ message_id: id, state: saved });
        await vi.waitFor(() =>
            expect(worker.initialize).toHaveBeenCalledTimes(2),
        );
    });

    it("treats a reply carrying both state and an error as state", async () => {
        const { worker, posted, container, id } = await asked();
        await answer({
            message_id: id,
            state: saved,
            error: { code: 500, message: "and an error" },
        });
        await vi.waitFor(() =>
            expect(worker.initialize).toHaveBeenCalledTimes(2),
        );
        expect(notice(container)).not.toContain("and an error");
        report(worker, "work");
        expect(reports(posted)).toHaveLength(1);
    });

    it("ignores an error owed to a document that has been rebuilt", async () => {
        const { worker, requests, posted, container, root, store, id } =
            await asked();
        await act(async () => {
            root.render(
                <DoenetMLWithStore
                    store={store}
                    doenetML="<p>b</p>"
                    activityId="act"
                    docId="doc"
                    flags={{ allowLoadState: true }}
                />,
            );
        });
        await vi.waitFor(() => expect(requests).toHaveLength(2));
        expect(requests[1].message_id).not.toBe(id);
        await answer({
            message_id: id,
            error: { code: 500, message: "owed to the old one" },
        });
        expect(notice(container)).not.toContain("owed to the old one");
        await vi.waitFor(() =>
            expect(worker.setStateReporter.mock.calls.length).toBeGreaterThan(
                1,
            ),
        );
        await holdRunsOut(store);
        report(worker, "work");
        expect(reports(posted)).toHaveLength(1);
    });

    it("surfaces an error carrying a message but no code, and holds", async () => {
        const { worker, posted, container, id } = await asked();
        await answer({ message_id: id, error: { message: "no code here" } });
        expect(notice(container)).toContain("no code here");
        report(worker, "work");
        expect(reports(posted)).toHaveLength(0);
    });

    it("ignores each code of a page that does not speak SPLICE", async () => {
        vi.spyOn(console, "log").mockImplementation(() => {});
        try {
            for (const code of [
                "unsupported_subject",
                "unauthorized",
                "wrong_origin",
                "bad_request",
            ]) {
                const { worker, posted, container, store, id } = await asked();
                await answer({
                    message_id: id,
                    error: { code, message: `a ${code} page` },
                });
                expect(notice(container), code).toBe("");
                await holdRunsOut(store);
                report(worker, "work");
                expect(reports(posted), code).toHaveLength(1);
                for (const c of cleanups.splice(0)) await c();
            }
        } finally {
            vi.restoreAllMocks();
        }
    });

    it("holds every viewer with a request open on an unaddressed error", async () => {
        const first = await asked({ activityId: "A" });
        const second = await asked({ activityId: "B" });
        await answer({
            message_id: null,
            error: { code: 500, message: "storage unavailable" },
        });
        // The second mount's spy is the one that sees every post now.
        const posted = second.posted;
        for (const { worker, container } of [first, second]) {
            expect(notice(container)).toContain("storage unavailable");
            expect(
                [...container.querySelectorAll("button")].filter(
                    (b) => b.textContent === "Replace saved work with this",
                ),
            ).toHaveLength(1);
            report(worker, "work");
        }
        expect(reports(posted)).toEqual([]);
        // Saving is held, not broken: the reader's choice sends each.
        for (const { container } of [first, second]) {
            await act(async () =>
                [...container.querySelectorAll("button")]
                    .find(
                        (b) => b.textContent === "Replace saved work with this",
                    )!
                    .click(),
            );
        }
        expect(
            reports(posted)
                .map((m) => m.activity_id)
                .sort(),
        ).toEqual(["A", "B"]);
    });

    it("leaves the request open after an error, so a second answerer's error is heard", async () => {
        const { container, id } = await asked();
        await answer({
            message_id: id,
            error: { code: 500, message: "first" },
        });
        expect(notice(container)).toContain("first");
        await answer({
            message_id: id,
            error: { code: 503, message: "second" },
        });
        expect(notice(container)).toContain("second");
        expect(notice(container)).not.toContain("first");
    });

    it("ignores a later answerer's error once state has been adopted", async () => {
        const { worker, posted, container, id } = await asked();
        await answer({ message_id: id, state: saved });
        await vi.waitFor(() =>
            expect(worker.initialize).toHaveBeenCalledTimes(2),
        );
        await answer({
            message_id: id,
            error: { code: 500, message: "too late" },
        });
        expect(notice(container)).not.toContain("too late");
        report(worker, "work");
        expect(reports(posted)).toHaveLength(1);
    });

    it("leaves a working document and the reader's work alone on a late error, and tells the host nothing went wrong", async () => {
        const setIsInErrorState = vi.fn();
        const { worker, posted, container, store, id } = await asked({
            setIsInErrorState,
        });
        await holdRunsOut(store);
        // The reader has worked, and it was saved.
        report(worker, "work before");
        expect(reports(posted)).toHaveLength(1);

        await answer({
            message_id: id,
            error: { code: 500, message: "late host error" },
        });
        // A notice, not an alert; the document not rebuilt.
        expect(notice(container)).toContain("late host error");
        expect(container.querySelector("[role='alert']")).toBeNull();
        expect(worker.initialize).toHaveBeenCalledTimes(1);
        expect(container.querySelector(".doenet-viewer")).not.toBeNull();
        expect(setIsInErrorState).not.toHaveBeenCalledWith(true);
    });
});

/**
 * Nothing is reported until the host has answered whether it has saved
 * work, so the document that starts meanwhile isn't stored over work the
 * host was slow to give (#5943).
 */
describe("while the host has not answered", () => {
    const reports = (posted: any[]) =>
        posted
            .filter((m) => m.subject === "SPLICE.reportScoreAndState")
            .map((m) => m.state.coreState);
    const report = (worker: ReturnType<typeof fakeWorker>, state: string) =>
        (worker.setStateReporter.mock.calls.at(-1)![0] as (r: unknown) => void)(
            { score: 0, state: { coreState: state } },
        );
    const flush = () =>
        act(async () => {
            window.dispatchEvent(
                new MessageEvent("message", {
                    data: { subject: "SPLICE.flushState", message_id: "f" },
                    origin: window.location.origin,
                }),
            );
        });
    const acknowledged = (posted: any[]) =>
        posted.some((m) => m.subject === "SPLICE.flushState.response");

    async function asked(props: Record<string, unknown> = {}) {
        const mounted = await mount({
            flags: { allowLoadState: true },
            ...props,
        });
        await vi.waitFor(() => expect(mounted.requests).toHaveLength(1));
        await vi.waitFor(() =>
            expect(mounted.worker.setStateReporter).toHaveBeenCalled(),
        );
        return { ...mounted, id: mounted.requests[0].message_id };
    }

    it("reports what it held once the host says nothing is saved", async () => {
        const { worker, posted, id } = await asked();
        report(worker, "blank");
        report(worker, "typed");
        expect(reports(posted)).toEqual([]);
        await answer({ message_id: id, state: null });
        expect(reports(posted)).toEqual(["typed"]);
        report(worker, "more");
        expect(reports(posted)).toEqual(["typed", "more"]);
    });

    it("takes an empty state for nothing saved, and an unusable one for no answer", async () => {
        const { worker, posted, id } = await asked();
        report(worker, "typed");
        for (const state of [[], "", { cid: "another source" }]) {
            await answer({ message_id: id, state });
            expect(reports(posted), JSON.stringify(state)).toEqual([]);
        }
        await answer({ message_id: id, state: {} });
        expect(reports(posted)).toEqual(["typed"]);
        expect(worker.initialize).toHaveBeenCalledTimes(1);
    });

    it("never reports the document that a restored one replaces", async () => {
        const { worker, posted, id } = await asked();
        report(worker, "blank");
        // The answer's document is held until it has loaded.
        let load!: () => void;
        const loads = worker.returnDast.getMockImplementation()!;
        worker.returnDast.mockImplementation(async () => {
            await new Promise<void>((r) => (load = r));
            return loads();
        });
        worker.stateRestore.mockResolvedValue("restored");
        await answer({ message_id: id, state: saved });
        report(worker, "blank, late");
        await vi.waitFor(() => expect(load).toBeDefined());
        expect(reports(posted)).toEqual([]);
        report(worker, "restored");
        expect(reports(posted)).toEqual([]);
        await act(async () => load());
        await vi.waitFor(() => expect(reports(posted)).toEqual(["restored"]));
    });

    it("reports what the reader did after ten seconds with no answer", async () => {
        vi.useFakeTimers({
            toFake: ["setTimeout", "clearTimeout"],
            shouldAdvanceTime: true,
        });
        cleanups.push(async () => {
            vi.useRealTimers();
        });
        const { store, worker, posted, requests, id } = await asked();
        noteReaderAction(store.instance, "updateValue");
        report(worker, "typed");
        await act(async () => vi.advanceTimersByTime(GET_STATE_HOLD_MS - 2000));
        expect(reports(posted)).toEqual([]);
        await act(async () => vi.advanceTimersByTime(2000));
        expect(reports(posted)).toEqual(["typed"]);
        // The request is still open: a later answer restores the work.
        await answer({ message_id: id, state: saved });
        await vi.waitFor(() =>
            expect(worker.initialize).toHaveBeenCalledTimes(2),
        );
        expect(requests).toHaveLength(1);
    });

    it("sends nothing as the page hides, and keeps it for a page that comes back", async () => {
        const { worker, posted, id } = await asked();
        report(worker, "typed");
        window.dispatchEvent(new Event("pagehide"));
        expect(reports(posted)).toEqual([]);
        await answer({ message_id: id, state: null });
        expect(reports(posted)).toEqual(["typed"]);
    });

    it("answers SPLICE.flushState once the host has answered", async () => {
        const { worker, posted, id } = await asked();
        report(worker, "typed");
        await flush();
        expect(worker.flushState).not.toHaveBeenCalled();
        expect(acknowledged(posted)).toBe(false);
        await answer({ message_id: id, state: null });
        await vi.waitFor(() => expect(acknowledged(posted)).toBe(true));
        expect(worker.flushState).toHaveBeenCalledTimes(1);
        expect(
            posted
                .map((m) => m.subject)
                .filter((s) => /reportScore|flushState/.test(s)),
        ).toEqual(["SPLICE.reportScoreAndState", "SPLICE.flushState.response"]);
    });

    it("answers SPLICE.flushState with no report once the host has failed, or given the work", async () => {
        for (const given of [
            { error: { code: 500, message: "no" } },
            { state: saved },
        ]) {
            const { worker, posted, id } = await asked();
            report(worker, "blank");
            await flush();
            expect(acknowledged(posted)).toBe(false);
            await answer({ message_id: id, ...given });
            await vi.waitFor(() => expect(acknowledged(posted)).toBe(true));
            expect(reports(posted)).toEqual([]);
            for (const c of cleanups.splice(0)) await c();
        }
    });

    it("sends nothing as the document is taken away", async () => {
        const { worker, posted, root, store } = await asked();
        report(worker, "blank");
        await act(async () => root.render(null));
        // The worker's last report, as it ends.
        report(worker, "last");
        expect(reports(posted)).toEqual([]);
        expect(store.instance.stateSaveHold?.reason).toBe("asking");
    });
});
