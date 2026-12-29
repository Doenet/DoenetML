// @vitest-environment jsdom
/**
 * The "This document contains errors!" banner is decided at load, as
 * `DoenetViewer`'s is (`hasInitialError`): an error that appears after an
 * update does not raise it, and a fresh load decides it again.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { expect, it } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const BANNER = "This document contains errors!";

const root = (diagnostics: object[]) =>
    ({
        type: "root",
        children: [{ type: "element", id: 0 }],
        elements: [
            {
                type: "element",
                name: "document",
                children: [{ type: "element", id: 1 }],
                data: { id: 0, props: {} },
            },
            {
                type: "element",
                name: "p",
                children: ["fine"],
                data: { id: 1, props: {} },
            },
        ],
        diagnostics,
    }) as any;

it("is decided at load, not by an error an update brings", async () => {
    const store = createDoenetStore();
    store.dispatch(_dastReducerActions._setFlatDastRoot(root([])));
    const container = document.createElement("div");
    const view = createRoot(container);
    await act(async () => {
        view.render(
            <Provider store={store}>
                <Element id={0} ancestors="" annotation="original" />
            </Provider>,
        );
    });
    expect(container.textContent).not.toContain(BANNER);

    // An update makes the paragraph an error box: no banner, as
    // `DoenetViewer` raises none after its load.
    await act(async () => {
        store.dispatch(
            _dastReducerActions.processElementUpdates({
                1: {
                    newFlatDastElement: {
                        type: "error",
                        message: "late",
                        data: { id: 1 },
                    },
                },
            } as any),
        );
    });
    expect(container.textContent).toContain("Error: late");
    expect(container.textContent).not.toContain(BANNER);

    // A fresh load with an error diagnostic raises it.
    await act(async () => {
        store.dispatch(
            _dastReducerActions._setFlatDastRoot(
                root([{ type: "error", message: "at load" }]),
            ),
        );
    });
    expect(container.textContent).toContain(BANNER);
    await act(async () => view.unmount());
});
