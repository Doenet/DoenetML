// @vitest-environment jsdom
/**
 * An action sent to a worker that a new load replaces (`startNewLoad`):
 * it settles at once, so a field waiting on its answer takes the new
 * document's values, and an answer that comes anyway changes nothing.
 */
import "../src/index";
import { describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { coreThunks } from "../src/state/redux-slices/core/thunks";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { startNewLoad } from "../src/state/instance";

const action = {
    component: "textInput",
    componentIdx: 0,
    actionName: "updateImmediateValue",
    args: { text: "9" },
} as any;

function storeWithElement() {
    const store = createDoenetStore();
    store.dispatch(
        _dastReducerActions._setFlatDastRoot({
            type: "root",
            children: [{ type: "element", id: 0 }],
            elements: [
                {
                    type: "element",
                    name: "textInput",
                    children: [],
                    data: { id: 0, props: { immediateValue: "" } },
                },
            ],
            warnings: [],
        } as any),
    );
    return store;
}

const immediateValue = (store: ReturnType<typeof createDoenetStore>) =>
    (store.getState().dast.flatDastRoot.elements[0] as any).data.props
        .immediateValue;

describe("an action whose load is overtaken", () => {
    it("settles at once when a new load starts, though its worker never answers", async () => {
        const store = storeWithElement();
        store.instance.worker = {
            dispatchAction: vi.fn(() => new Promise(() => {})),
        } as any;
        let settled = false;
        const sent = Promise.resolve(
            store.dispatch(coreThunks.dispatchAction(action)),
        ).then(() => {
            settled = true;
        });
        await new Promise((r) => setTimeout(r, 10));
        expect(settled).toBe(false);

        startNewLoad(store.instance);
        await sent;
        expect(settled).toBe(true);
        expect(immediateValue(store)).toBe("");
    });

    it("drops an answer that comes after a new load started", async () => {
        const store = storeWithElement();
        let answer!: (updates: unknown) => void;
        store.instance.worker = {
            dispatchAction: vi.fn(
                () => new Promise((resolve) => (answer = resolve)),
            ),
            diagnostics: vi.fn(async () => []),
        } as any;
        const sent = store.dispatch(coreThunks.dispatchAction(action));
        startNewLoad(store.instance);
        answer({
            payload: {
                0: {
                    type: "elementUpdate",
                    changedState: { immediateValue: "9" },
                },
            },
        });
        await sent;
        expect(immediateValue(store)).toBe("");
    });

    it("takes its answer when no load starts, and leaves nothing waiting", async () => {
        const store = storeWithElement();
        store.instance.worker = {
            dispatchAction: vi.fn(async () => ({
                payload: {
                    0: {
                        type: "elementUpdate",
                        changedState: { immediateValue: "9" },
                    },
                },
            })),
            diagnostics: vi.fn(async () => []),
        } as any;
        await store.dispatch(coreThunks.dispatchAction(action));
        expect(immediateValue(store)).toBe("9");
        expect(store.instance.onLoadOvertaken?.size ?? 0).toBe(0);
    });
});

describe("a host's submitAllAnswers whose load is overtaken", () => {
    /** The store, its element the document. */
    function storeWithDocument() {
        const store = storeWithElement();
        const root = structuredClone(store.getState().dast.flatDastRoot);
        (root.elements[0] as any).name = "document";
        store.dispatch(_dastReducerActions._setFlatDastRoot(root));
        return store;
    }

    it("says it failed at once when a new load starts, though its worker never answers", async () => {
        const store = storeWithDocument();
        store.instance.worker = {
            dispatchAction: vi.fn(() => new Promise(() => {})),
        } as any;
        const sent = store.dispatch(coreThunks.submitAllAnswers());
        startNewLoad(store.instance);
        expect(await sent).toBe(false);
    });

    it("drops an answer that comes after a new load started", async () => {
        const store = storeWithDocument();
        let answer!: (updates: unknown) => void;
        store.instance.worker = {
            dispatchAction: vi.fn(
                () => new Promise((resolve) => (answer = resolve)),
            ),
            diagnostics: vi.fn(async () => []),
        } as any;
        const sent = store.dispatch(coreThunks.submitAllAnswers());
        answer({
            payload: {
                0: {
                    type: "elementUpdate",
                    changedState: { immediateValue: "9" },
                },
            },
        });
        startNewLoad(store.instance);
        expect(await sent).toBe(false);
        expect(immediateValue(store)).toBe("");
    });
});
