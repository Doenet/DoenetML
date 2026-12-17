// @vitest-environment jsdom
/**
 * An `<animateFromSequence>`'s clock is the worker's (ADR 0120, Decision
 * 1): the worker tells the core the time at `nextWakeAt`, and the steps
 * reach the viewer as replies it did not ask for. The renderer draws
 * nothing and sends nothing.
 */
import "../src/index";
import React from "react";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { afterEach, expect, test, vi } from "vitest";
import { AnimateFromSequence } from "../src/renderers/doenet/animate-from-sequence";
import { Element } from "../src/renderers";
import { browserStore, openWithCells } from "./utils/cells-viewer";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

afterEach(() => {
    vi.useRealTimers();
});

test("the renderer draws nothing and sends nothing, on or off", async () => {
    vi.useFakeTimers();
    const dispatched: unknown[] = [];
    const store = {
        getState: () => ({}),
        subscribe: () => () => {},
        dispatch: (action: unknown) => {
            dispatched.push(action);
            return Promise.resolve();
        },
    } as any;
    const container = document.createElement("div");
    const root = createRoot(container);
    for (const animationOn of [true, false]) {
        await act(() =>
            root.render(
                <Provider store={store}>
                    <AnimateFromSequence
                        node={
                            {
                                type: "element",
                                name: "animateFromSequence",
                                attributes: {},
                                children: [],
                                data: {
                                    id: 7,
                                    props: {
                                        animationOn,
                                        animationInterval: 200,
                                    },
                                },
                            } as any
                        }
                        ancestors=""
                    />
                </Provider>,
            ),
        );
        await act(() => vi.advanceTimersByTimeAsync(1000));
    }
    expect(dispatched).toHaveLength(0);
    expect(container.innerHTML).toBe("");
    await act(() => root.unmount());
});

test("the worker steps the animation every animationInterval, and the viewer is told", async () => {
    const doc = await openWithCells(
        `<animateFromSequence name="a" from="1" to="9" animationOn animationInterval="50"/><p>$a.value</p>`,
    );
    const container = document.createElement("div");
    const root = createRoot(container);
    act(() =>
        root.render(
            <Provider store={browserStore}>
                <Element
                    id={doc.flat().children[0].id}
                    ancestors=""
                    annotation="original"
                />
            </Provider>,
        ),
    );
    /** What the paragraph shows. */
    const shown = () => container.textContent;
    const first = shown();
    await vi.waitFor(() => expect(shown()).not.toBe(first), {
        timeout: 2000,
    });
    await act(() => root.unmount());
});
