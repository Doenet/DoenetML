// @vitest-environment jsdom
/**
 * What the document refused of a reader's action (ADR 0120 step D): the
 * cells worker sends it with the action's response, and the prototype
 * tells it after the element acted on, for a few seconds, as a note, not
 * an error box. Nothing keeps it.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { Provider } from "react-redux";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { coreThunks } from "../src/state/redux-slices/core/thunks";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { REFUSAL_NOTE_MS } from "../src/state/refusal-notes";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const action = {
    component: "p",
    componentIdx: 0,
    actionName: "submitAllAnswers",
    args: {},
} as any;

function storeWithParagraph() {
    const store = createDoenetStore();
    store.dispatch(
        _dastReducerActions._setFlatDastRoot({
            type: "root",
            children: [{ type: "element", id: 0 }],
            elements: [
                {
                    type: "element",
                    name: "p",
                    children: ["hello"],
                    data: { id: 0, props: {} },
                },
            ],
            warnings: [],
        } as any),
    );
    return store;
}

let root: Root | undefined;
afterEach(() => {
    act(() => root?.unmount());
    root = undefined;
    vi.useRealTimers();
});

function draw(store: ReturnType<typeof createDoenetStore>) {
    const container = document.createElement("div");
    container.className = "doenet-document";
    document.body.append(container);
    root = createRoot(container);
    act(() =>
        root!.render(
            <Provider store={store}>
                <Element id={0} />
            </Provider>,
        ),
    );
    return container;
}

describe("a refused request", () => {
    it("is told after its element for a few seconds, then goes", async () => {
        vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
        const store = storeWithParagraph();
        store.instance.worker = {
            dispatchAction: vi.fn(async () => ({
                payload: {},
                refusedRequests: [
                    {
                        component: 0,
                        code: "cells-too-large",
                        message:
                            "That change would make the document too large.",
                        reason: "tooLarge",
                    },
                ],
            })),
            diagnostics: vi.fn(async () => []),
        } as any;
        const container = draw(store);
        expect(container.querySelector(".doenet-refusal-note")).toBeNull();

        await act(async () => {
            await store.dispatch(coreThunks.dispatchAction(action));
        });
        const note = container.querySelector(".doenet-refusal-note")!;
        expect(note.textContent).toBe(
            "That change would make the document too large.",
        );
        expect(note.getAttribute("role")).toBe("status");
        expect(note.getAttribute("data-refusal-reason")).toBe("tooLarge");
        // After the paragraph, not in place of it, and no error box.
        expect(note.previousElementSibling?.textContent).toBe("hello");
        expect(container.querySelector(".dast-error")).toBeNull();

        act(() => vi.advanceTimersByTime(REFUSAL_NOTE_MS + 1));
        expect(container.querySelector(".doenet-refusal-note")).toBeNull();
    });

    it("shows nothing for a refusal at no drawn element", async () => {
        const store = storeWithParagraph();
        store.instance.worker = {
            dispatchAction: vi.fn(async () => ({
                payload: {},
                refusedRequests: [
                    {
                        component: 99999,
                        code: "cells-action-no-element",
                        message: "no element 99999 takes the action flyAway",
                        reason: "notAllowedNow",
                    },
                ],
            })),
            diagnostics: vi.fn(async () => []),
        } as any;
        const container = draw(store);
        await act(async () => {
            await store.dispatch(coreThunks.dispatchAction(action));
        });
        expect(container.querySelector(".doenet-refusal-note")).toBeNull();
        expect(container.textContent).toBe("hello");
    });

    it("shows nothing when the action refused nothing", async () => {
        const store = storeWithParagraph();
        store.instance.worker = {
            dispatchAction: vi.fn(async () => ({ payload: {} })),
            diagnostics: vi.fn(async () => []),
        } as any;
        const container = draw(store);
        await act(async () => {
            await store.dispatch(coreThunks.dispatchAction(action));
        });
        expect(container.querySelector(".doenet-refusal-note")).toBeNull();
    });
});
