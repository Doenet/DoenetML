// @vitest-environment jsdom
/**
 * `initializeCounters`: `DoenetML` hands the host's starting numbers to the
 * core's worker, and loads the document again when they change (#3996).
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { DoenetMLWithStore } from "../src/DoenetML";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

it("hands initializeCounters to the worker, and reloads for others", async () => {
    const store = createDoenetStore();
    const initialize = vi.fn(async (_: any) => {});
    store.instance.worker = {
        setSource: vi.fn(async () => {}),
        initialize,
        setStateReporter: vi.fn(),
        setEventSender: vi.fn(),
        setSolutionViewRequester: vi.fn(),
        returnDast: vi.fn(async () => ({
            type: "root",
            children: [],
            elements: [],
            warnings: [],
            errors: [],
        })),
        generatedVariant: vi.fn(async () => null),
        variant: vi.fn(async () => null),
        diagnostics: vi.fn(async () => []),
        documentStructure: vi.fn(async () => null),
        setCoreType: vi.fn(),
    } as any;
    const root = createRoot(document.createElement("div"));
    const render = (initializeCounters?: Record<string, number>) =>
        act(async () =>
            root.render(
                <DoenetMLWithStore
                    store={store}
                    doenetML="<section/>"
                    initializeCounters={initializeCounters}
                />,
            ),
        );
    try {
        await render({ section: 4 });
        await vi.waitFor(() => expect(initialize).toHaveBeenCalledTimes(1));
        expect(initialize.mock.calls[0][0].initializeCounters).toEqual({
            section: 4,
        });
        // The same numbers in a new object load nothing.
        await render({ section: 4 });
        expect(initialize).toHaveBeenCalledTimes(1);
        await render({ section: 6 });
        await vi.waitFor(() => expect(initialize).toHaveBeenCalledTimes(2));
        expect(initialize.mock.calls[1][0].initializeCounters).toEqual({
            section: 6,
        });
    } finally {
        await act(async () => root.unmount());
    }
});
