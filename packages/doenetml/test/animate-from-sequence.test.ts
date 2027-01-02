// @vitest-environment jsdom
/**
 * The viewer keeps the clock of a document's animations (ADR 0116 in
 * `packages/cells-core`), whether or not they are drawn: it tells the worker
 * the time (`advanceClock`) when the last answer said (`wakeIn`), each timer
 * set once the step before is answered, until nothing waits for it.
 */
import "../src/index";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { coreThunks } from "../src/state/redux-slices/core/thunks";
import { startNewLoad } from "../src/state/instance";

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

const press = {
    component: "callAction",
    componentIdx: 3,
    actionName: "callAction",
} as any;

/** A document whose actions answer `wakeIn`, and each step of its clock
 * `steps`' next, the last again once they run out. */
function documentWith(wakeIn: number | null | undefined, steps: any[]) {
    const store = createDoenetStore();
    const next = () => (steps.length > 1 ? steps.shift() : steps[0]);
    const advanceClock = vi.fn(async () => ({ payload: {}, wakeIn: next() }));
    store.instance.worker = {
        dispatchAction: vi.fn(async () => ({ payload: {}, wakeIn })),
        advanceClock,
        diagnostics: vi.fn(async () => []),
    } as any;
    return {
        store,
        advanceClock,
        press: () => store.dispatch(coreThunks.dispatchAction(press)),
    };
}

test("tells the time as each answer says, and no more once nothing waits for it", async () => {
    const d = documentWith(200, [200, 200, null]);
    await vi.advanceTimersByTimeAsync(1000);
    expect(d.advanceClock).toHaveBeenCalledTimes(0);

    await d.press();
    await vi.advanceTimersByTimeAsync(199);
    expect(d.advanceClock).toHaveBeenCalledTimes(0);
    await vi.advanceTimersByTimeAsync(1);
    expect(d.advanceClock).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(400);
    expect(d.advanceClock).toHaveBeenCalledTimes(3);
    await vi.advanceTimersByTimeAsync(1000);
    expect(d.advanceClock).toHaveBeenCalledTimes(3);
});

test("stops when an action stops the animation, or another document loads", async () => {
    const d = documentWith(200, [200]);
    await d.press();
    (d.store.instance.worker as any).dispatchAction = async () => ({
        payload: {},
        wakeIn: null,
    });
    await d.press();
    await vi.advanceTimersByTimeAsync(1000);
    expect(d.advanceClock).toHaveBeenCalledTimes(0);

    const other = documentWith(200, [200]);
    await other.press();
    startNewLoad(other.store.instance);
    await vi.advanceTimersByTimeAsync(1000);
    expect(other.advanceClock).toHaveBeenCalledTimes(0);
});

test("waits while the document waits for the saved work", async () => {
    const d = documentWith(200, [200]);
    await d.press();
    d.store.instance.waitingForSavedWork = true;
    await vi.advanceTimersByTimeAsync(1000);
    expect(d.advanceClock).toHaveBeenCalledTimes(0);
    d.store.instance.waitingForSavedWork = false;
    await vi.advanceTimersByTimeAsync(300);
    expect(d.advanceClock).toHaveBeenCalled();
});
