// @vitest-environment jsdom
/**
 * The `<animateFromSequence>` renderer is its animation's clock (ADR 0116 in
 * `packages/cells-core`): while `animationOn` holds it sends
 * `advanceAnimation` every `animationInterval` ms, each timer set once the
 * step before is answered, and it stops when the animation does.
 */
import "../src/index";
import React from "react";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { AnimateFromSequence } from "../src/renderers/doenet/animate-from-sequence";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

/** A store that only counts what is dispatched to it, each dispatch
 * answered at once. */
function countingStore() {
    const dispatched: unknown[] = [];
    const store = {
        getState: () => ({}),
        subscribe: () => () => {},
        dispatch: (action: unknown) => {
            dispatched.push(action);
            return Promise.resolve();
        },
    };
    return { store: store as any, dispatched };
}

function node(animationOn: boolean, animationInterval: number) {
    return {
        type: "element",
        name: "animateFromSequence",
        attributes: {},
        children: [],
        data: { id: 7, props: { animationOn, animationInterval } },
    } as any;
}

let container: HTMLDivElement;
beforeEach(() => {
    vi.useFakeTimers();
    container = document.createElement("div");
});
afterEach(() => {
    vi.useRealTimers();
});

test("steps every animationInterval while on, and stops when off", async () => {
    const { store, dispatched } = countingStore();
    const root = createRoot(container);
    const render = (on: boolean) =>
        act(() =>
            root.render(
                <Provider store={store}>
                    <AnimateFromSequence node={node(on, 200)} ancestors="" />
                </Provider>,
            ),
        );

    await render(false);
    await act(() => vi.advanceTimersByTimeAsync(1000));
    expect(dispatched).toHaveLength(0);
    expect(container.innerHTML).toBe("");

    await render(true);
    await act(() => vi.advanceTimersByTimeAsync(199));
    expect(dispatched).toHaveLength(0);
    await act(() => vi.advanceTimersByTimeAsync(1));
    expect(dispatched).toHaveLength(1);
    await act(() => vi.advanceTimersByTimeAsync(400));
    expect(dispatched).toHaveLength(3);

    await render(false);
    await act(() => vi.advanceTimersByTimeAsync(1000));
    expect(dispatched).toHaveLength(3);
    await act(() => root.unmount());
});
