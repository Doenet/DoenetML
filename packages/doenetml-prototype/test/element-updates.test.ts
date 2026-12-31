// @vitest-environment jsdom
/**
 * `processElementUpdates` without Immer (#2931): an update makes a new
 * object of only the elements it names, so every other element keeps its
 * identity and its `Element` does not render; props merge, children are
 * replaced, and a new element is put in.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import { describe, expect, it } from "vitest";
import { configureStore } from "@reduxjs/toolkit";
import {
    _dastReducerActions,
    dastReducer,
} from "../src/state/redux-slices/dast";

function storeWith(n: number) {
    const store = configureStore({ reducer: { dast: dastReducer } });
    const elements: any[] = [];
    for (let i = 0; i < n; i++) {
        elements.push({
            type: "element",
            name: "number",
            attributes: {},
            children: [],
            data: { id: i, props: { text: String(i), other: "kept" } },
        });
    }
    store.dispatch(
        _dastReducerActions._setFlatDastRoot({
            type: "root",
            children: [{ id: 0, annotation: "original" }],
            elements,
            warnings: [],
            errors: [],
        } as any),
    );
    return store;
}

const elementsOf = (store: ReturnType<typeof storeWith>) =>
    store.getState().dast.flatDastRoot.elements as any[];

describe("processElementUpdates", () => {
    it("makes new only the elements an update names", () => {
        const store = storeWith(5);
        const before = elementsOf(store);
        store.dispatch(
            _dastReducerActions.processElementUpdates({
                1: { type: "elementUpdate", changedState: { text: "one" } },
                3: {
                    type: "elementUpdate",
                    newChildren: ["x", { id: 4, annotation: "original" }],
                },
            } as any),
        );
        const after = elementsOf(store);
        expect(after).not.toBe(before);
        for (const i of [0, 2, 4]) expect(after[i]).toBe(before[i]);
        expect(after[1]).not.toBe(before[1]);
        expect(after[1].data.props).toEqual({ text: "one", other: "kept" });
        // The state before is untouched.
        expect(before[1].data.props.text).toBe("1");
        expect(after[3].children).toEqual([
            "x",
            { id: 4, annotation: "original" },
        ]);
        expect(after[3].data).toBe(before[3].data);
        // The rest of the state is as it was.
        expect(store.getState().dast.source).toBe("");
    });

    it("puts in a new element the update carries", () => {
        const store = storeWith(2);
        const element = {
            type: "element",
            name: "_fragment",
            attributes: {},
            children: [],
            data: { id: 2 },
        };
        store.dispatch(
            _dastReducerActions.processElementUpdates({
                2: { newFlatDastElement: element },
            } as any),
        );
        expect(elementsOf(store)[2]).toEqual(element);
    });

    it("leaves the store as it was for an update of no element", () => {
        const store = storeWith(1);
        const before = elementsOf(store);
        const error = console.error;
        console.error = () => {};
        try {
            store.dispatch(
                _dastReducerActions.processElementUpdates({
                    7: { type: "elementUpdate", changedState: { text: "x" } },
                } as any),
            );
        } finally {
            console.error = error;
        }
        expect(elementsOf(store)).toEqual(before);
    });

    it("still refuses to update an error", () => {
        const store = storeWith(1);
        store.dispatch(
            _dastReducerActions.processElementUpdates({
                1: {
                    newFlatDastElement: {
                        type: "error",
                        message: "m",
                        data: { id: 1 },
                    },
                },
            } as any),
        );
        expect(() =>
            store.dispatch(
                _dastReducerActions.processElementUpdates({
                    1: { type: "elementUpdate", changedState: { x: 1 } },
                } as any),
            ),
        ).toThrow("Updating errors is not yet implemented");
    });
});
