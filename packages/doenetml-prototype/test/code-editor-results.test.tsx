// @vitest-environment jsdom
/**
 * A code editor with `showResults` draws its committed value beside it as
 * a document of its own, as the current viewer's `EditorViewer` does: its
 * own store and worker, its ids after the editor's (`<id>::`), and a new
 * value redrawn there once the editor commits it.
 *
 * The page's `Worker` is replaced by one that runs the cells core on this
 * thread, as `instances.test.tsx` does, so each `DoenetML` starts its own.
 */
// Render as in a browser, where the results are drawn.
vi.hoisted(() => {
    process.env.browser = "true";
});
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import { Provider } from "react-redux";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import * as Comlink from "comlink";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { DoenetMLWithStore } from "../src/DoenetML";
import { doenetGlobalConfig } from "../src/global-config";
import { createDoenetStore } from "../src/state/store";
import { coreActions } from "../src/state/redux-slices/core";
// The cells worker is read from its source, as the worker's own tests do.
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

// The editor itself is not what is tested: a plain text area stands in.
/** The editor's cursor moves, as CodeMirror reports it. */
const moveCursor = { to: (_offset: number) => {} };
/** The core the editor's language server is given. */
const languageServerCore: { last?: Record<string, unknown> } = {};
vi.mock("@doenet/codemirror", () => ({
    CodeMirror: ({
        value,
        onCursorChange,
        languageServerRef,
        ...props
    }: {
        value: string;
        onCursorChange?: (s: { main: { head: number } }) => void;
        languageServerRef?: { current: unknown };
        cellsWasmUrl?: string;
        doenetWorkerUrl?: string;
    }) => {
        languageServerCore.last = {
            cellsWasmUrl: props.cellsWasmUrl,
            doenetWorkerUrl: props.doenetWorkerUrl,
        };
        // A language server that describes the tag at the cursor.
        if (languageServerRef) {
            languageServerRef.current = {
                documentUri: "doc",
                lsp: {
                    requestContextHelp: async (_uri: string, offset: number) =>
                        offset === 1
                            ? {
                                  kind: "element",
                                  elementName: "p",
                                  summary: "A paragraph of inline content",
                                  docsSlug: "p",
                              }
                            : { kind: "none" },
                },
            };
        }
        moveCursor.to = (offset) =>
            onCursorChange?.({ main: { head: offset } });
        return <textarea readOnly value={value} />;
    },
}));

/** A `Worker` running the cells core on this thread. */
class InProcessWorker {
    static started: InProcessWorker[] = [];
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
    terminate() {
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
    doenetGlobalConfig.doenetCellsWorkerUrl = "cells-worker.js";
    (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
    // The panel pair watches its width, which jsdom has no observer of.
    (globalThis as any).ResizeObserver ??= class {
        observe() {}
        unobserve() {}
        disconnect() {}
    };
});

afterAll(() => {
    (globalThis as any).Worker = originalWorker;
    (globalThis as any).close = originalClose;
    doenetGlobalConfig.doenetCellsWorkerUrl = originalUrl;
});

describe("a code editor's results", () => {
    it("are drawn as a document of its own, as of the viewer's Update", async () => {
        const store = createDoenetStore();
        const container = document.createElement("div");
        document.body.append(container);
        const root = createRoot(container);
        try {
            await act(async () =>
                root.render(
                    <DoenetMLWithStore
                        store={store}
                        doenetML={
                            `<p name="q">outside</p>` +
                            `<codeEditor name="ce" showResults resultsLocation="end" ` +
                            `prefill="&lt;p name='q'>inside&lt;/p>"/>`
                        }
                    />,
                ),
            );
            await vi.waitFor(
                () =>
                    expect(
                        container.querySelector("#ce-viewer")?.textContent,
                    ).toContain("inside"),
                { timeout: 15_000 },
            );
            // The current viewer's editor frame: the editor panel, then the
            // viewer panel with its controls.
            const editor = container.querySelector("#ce")!;
            expect(editor.className).toBe("editor-panel");
            const viewerPanel = container.querySelector("#ce-viewer-panel")!;
            expect(viewerPanel.className).toBe("viewer-panel");
            expect(
                editor.compareDocumentPosition(viewerPanel) &
                    Node.DOCUMENT_POSITION_FOLLOWING,
            ).toBeTruthy();
            const button = container.querySelector<HTMLButtonElement>(
                "#ce-viewer-controls button",
            )!;
            expect(button.textContent?.trim()).toBe("Reset");
            expect(button.disabled).toBe(true);
            // The results' ids follow the editor's, so they do not repeat
            // the page's.
            const results = container.querySelector("#ce-viewer")!;
            expect(results.querySelector(`[id="ce::q"]`)).not.toBe(null);
            expect(container.querySelector("#q")?.textContent).toBe("outside");
            // The results run on a worker of their own.
            expect(InProcessWorker.started).toHaveLength(2);

            // The editor's language server runs the cells core, in its own
            // thread, and no other core's worker.
            expect(languageServerCore.last).toStrictEqual({
                cellsWasmUrl: new URL("cells_wasm_bg.wasm", location.href).href,
                doenetWorkerUrl: undefined,
            });

            // An edit is drawn there once the viewer is updated.
            const elements = store.getState().dast.flatDastRoot.elements;
            const ce = elements.findIndex(
                (e: any) => e?.type === "element" && e.name === "codeEditor",
            );
            for (const actionName of ["updateImmediateValue", "updateValue"]) {
                await act(async () => {
                    await store.dispatch(
                        coreActions.dispatchAction({
                            component: "codeEditor",
                            componentIdx: ce,
                            actionName,
                            args: { text: "<p name='q'>changed</p>" },
                        }),
                    );
                });
            }
            await vi.waitFor(() => {
                expect(button.textContent?.trim()).toBe("Update");
                expect(button.disabled).toBe(false);
            });
            expect(results.textContent).toContain("inside");
            await act(async () => button.click());
            await vi.waitFor(
                () => expect(results.textContent).toContain("changed"),
                { timeout: 15_000 },
            );
            expect(button.textContent?.trim()).toBe("Reset");
        } finally {
            await act(async () => root.unmount());
            container.remove();
        }
    }, 40_000);

    it("lists the diagnostics of the document it draws, by tab", async () => {
        const store = createDoenetStore();
        const container = document.createElement("div");
        document.body.append(container);
        const root = createRoot(container);
        try {
            await act(async () =>
                root.render(
                    <DoenetMLWithStore
                        store={store}
                        doenetML={
                            `<codeEditor name="ce" showResults ` +
                            `prefill="&lt;p>a&lt;/p>&lt;bogusTag/>"/>`
                        }
                    />,
                ),
            );
            const errorsTab = () =>
                container.querySelector<HTMLButtonElement>(
                    '[data-test="footer-tab-errors"]',
                )!;
            await vi.waitFor(
                () =>
                    expect(
                        Number(
                            errorsTab().querySelector(".diagnostic-tab-count")
                                ?.textContent,
                        ),
                    ).toBeGreaterThan(0),
                { timeout: 15_000 },
            );
            // The panel opens on context help; the errors tab shows the
            // errors, and pressed again closes the panel.
            expect(container.querySelector(".help-placeholder")).not.toBeNull();
            await act(async () => errorsTab().click());
            await vi.waitFor(() =>
                expect(
                    container.querySelector('[data-test="Error 0"]')
                        ?.textContent,
                ).toContain("bogusTag"),
            );
            await act(async () => errorsTab().click());
            expect(
                container.querySelector(".diagnostics-response-tabs-panels"),
            ).toBeNull();
        } finally {
            await act(async () => root.unmount());
            container.remove();
        }
    }, 40_000);

    it("shows context help for the tag at the cursor", async () => {
        const store = createDoenetStore();
        const container = document.createElement("div");
        document.body.append(container);
        const root = createRoot(container);
        try {
            await act(async () =>
                root.render(
                    <DoenetMLWithStore
                        store={store}
                        doenetML={`<codeEditor name="ce" prefill="&lt;p>a&lt;/p>"/>`}
                    />,
                ),
            );
            await vi.waitFor(
                () =>
                    expect(
                        container.querySelector("#ce .help-placeholder"),
                    ).not.toBeNull(),
                { timeout: 15_000 },
            );
            await act(async () => moveCursor.to(1));
            await vi.waitFor(() =>
                expect(
                    container.querySelector("#ce .help-element-title")
                        ?.textContent,
                ).toBe("<p> — A paragraph of inline content"),
            );
            await act(async () => moveCursor.to(5));
            await vi.waitFor(() =>
                expect(
                    container.querySelector("#ce .help-placeholder"),
                ).not.toBeNull(),
            );
        } finally {
            await act(async () => root.unmount());
            container.remove();
        }
    }, 40_000);

    it("lists the answers submitted in its viewer, which Reset clears", async () => {
        const store = createDoenetStore();
        const container = document.createElement("div");
        document.body.append(container);
        const root = createRoot(container);
        try {
            await act(async () =>
                root.render(
                    <DoenetMLWithStore
                        store={store}
                        doenetML={`<codeEditor name="ce" showResults prefill="&lt;p>a&lt;/p>"/>`}
                    />,
                ),
            );
            const count = () =>
                container.querySelector(
                    '[data-test="footer-tab-responses"] .diagnostic-tab-count',
                )?.textContent;
            await vi.waitFor(() => expect(count()).toBe("0"), {
                timeout: 15_000,
            });
            const button = container.querySelector<HTMLButtonElement>(
                '[data-test="Viewer Update Button"]',
            )!;
            expect(button.disabled).toBe(true);
            // A submission in the viewer's document, as it sends one; and
            // one of another document's, which is not the editor's.
            const submitted = (activityId: string) =>
                new MessageEvent("message", {
                    data: {
                        subject: "SPLICE.sendEvent",
                        data: {
                            activityId,
                            verb: "submitted",
                            object: JSON.stringify({ rootName: "a" }),
                            result: JSON.stringify({
                                response: ["hi"],
                                componentTypes: ["text"],
                                creditAchieved: 0.5,
                            }),
                        },
                    },
                });
            await act(async () => {
                window.dispatchEvent(submitted("ce"));
                window.dispatchEvent(submitted("elsewhere"));
            });
            expect(count()).toBe("1");
            expect(button.disabled).toBe(false);
            expect(button.textContent?.trim()).toBe("Reset");
            await act(async () =>
                container
                    .querySelector<HTMLButtonElement>(
                        '[data-test="footer-tab-responses"]',
                    )!
                    .click(),
            );
            const cells = Array.from(
                container.querySelectorAll(
                    ".diagnostics-response-tabs-panels td",
                ),
            ).map((td) => td.textContent);
            expect(cells.slice(0, 3)).toEqual(["a", "hi", "50%"]);
            await act(async () => button.click());
            expect(count()).toBe("0");
            expect(button.disabled).toBe(true);
        } finally {
            await act(async () => root.unmount());
            container.remove();
        }
    }, 40_000);

    it("picks the variant its viewer draws", async () => {
        const store = createDoenetStore();
        const container = document.createElement("div");
        document.body.append(container);
        const root = createRoot(container);
        try {
            await act(async () =>
                root.render(
                    <DoenetMLWithStore
                        store={store}
                        doenetML={
                            `<codeEditor name="ce" showResults prefill="` +
                            `&lt;variantControl numVariants='3'/>` +
                            `&lt;p name='p'>n: &lt;selectFromSequence from='1' to='3'/>&lt;/p>"/>`
                        }
                    />,
                ),
            );
            const picked = () =>
                container.querySelector("#ce-viewer-controls .select-button")
                    ?.textContent;
            await vi.waitFor(() => expect(picked()).toBe("a"), {
                timeout: 15_000,
            });
            const text = () =>
                container.querySelector('[id="ce::p"]')?.textContent;
            const first = text();
            await act(async () =>
                container
                    .querySelector<HTMLButtonElement>(
                        '[data-test="Next Variant"]',
                    )!
                    .click(),
            );
            await vi.waitFor(() => expect(picked()).toBe("b"));
            await vi.waitFor(() => expect(text()).not.toBe(first), {
                timeout: 15_000,
            });
        } finally {
            await act(async () => root.unmount());
            container.remove();
        }
    }, 40_000);

    it("opens on the tab initialOpenTab names, or closed for none", async () => {
        for (const [tab, open] of [
            ["warnings", "warnings"],
            ["none", null],
            ["first", "help"],
            ["responses", "help"],
        ] as const) {
            const store = createDoenetStore();
            store.dispatch(
                _dastReducerActions._setFlatDastRoot({
                    type: "root",
                    children: [{ id: 0, annotation: "original" }],
                    elements: [
                        {
                            type: "element",
                            name: "codeEditor",
                            attributes: {},
                            children: [],
                            data: {
                                id: 0,
                                htmlId: "ce",
                                props: {
                                    immediateValue: "",
                                    value: "",
                                    width: "100%",
                                    height: "400px",
                                    readOnly: false,
                                    showResults: false,
                                    showFormatter: true,
                                    resultsLocation: "end",
                                    initialOpenTab: tab,
                                },
                            },
                        },
                    ],
                    warnings: [],
                } as any),
            );
            const container = document.createElement("div");
            document.body.append(container);
            const root = createRoot(container);
            try {
                await act(async () =>
                    root.render(
                        <Provider store={store}>
                            <Element
                                id={0}
                                ancestors=""
                                annotation="original"
                            />
                        </Provider>,
                    ),
                );
                const selected = container.querySelector(
                    '.footer-icons [aria-selected="true"]',
                );
                const panels = container.querySelector(
                    ".diagnostics-response-tabs-panels",
                );
                if (open === null) {
                    expect(panels, tab).toBeNull();
                } else {
                    expect(panels, tab).not.toBeNull();
                    expect(selected?.id, tab).toBe(open);
                }
            } finally {
                await act(async () => root.unmount());
                container.remove();
            }
        }
    });
});
