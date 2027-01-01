// @vitest-environment jsdom
/**
 * `DoenetViewer`'s force props (`forceDisable`, `forceShowCorrectness`,
 * `forceShowSolution`, `forceUnsuppressCheckWork`): `DoenetML` hands those
 * that are on to the cells worker among its flags (`forceFlagsOf`), and the
 * worker draws by them (`ForceFlags` in the core API's bridge).
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { DoenetMLWithStore, defaultFlags, forceFlagsOf } from "../src/DoenetML";
import { dastActions } from "../src/state/redux-slices/dast";
// The cells worker is read from its source, as the worker's own tests do.
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

beforeAll(async () => {
    await initCellsCore(
        readFileSync(
            resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
});

describe("forceFlagsOf", () => {
    it("keeps the force props that are on, and only those", () => {
        expect(
            forceFlagsOf({
                forceDisable: true,
                forceShowCorrectness: false,
                forceShowSolution: undefined,
                forceUnsuppressCheckWork: true,
            }),
        ).toEqual({ forceDisable: true, forceUnsuppressCheckWork: true });
        // None on: the flags are as without the props.
        expect(forceFlagsOf({})).toEqual({});
    });
});

describe("DoenetML's force props", () => {
    it("reach the worker among the flags, only when on", async () => {
        const store = createDoenetStore();
        const initialize = vi.fn(async () => {});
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
        (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
        const root = createRoot(document.createElement("div"));
        try {
            await act(async () => {
                root.render(
                    <DoenetMLWithStore
                        store={store}
                        doenetML="<p>a</p>"
                        forceDisable
                        forceShowCorrectness={false}
                        forceShowSolution
                    />,
                );
            });
            await vi.waitFor(() => expect(initialize).toHaveBeenCalled());
            const { flags } = (initialize.mock.calls.at(-1) as any[])[0];
            expect(flags).toMatchObject({
                forceDisable: true,
                forceShowSolution: true,
            });
            expect(flags).not.toHaveProperty("forceShowCorrectness");
            expect(flags).not.toHaveProperty("forceUnsuppressCheckWork");
        } finally {
            await act(async () => root.unmount());
        }
    });
});

describe("the force flags on the cells worker", () => {
    /** The `disabled` the view gives the document's `<textInput>`, loaded
     * with `flags`. */
    async function inputDisabled(flags: Record<string, unknown>) {
        const store = createDoenetStore();
        store.instance.worker = new CellsCoreWorker() as any;
        store.instance.host = {
            activityId: "act",
            docId: "doc",
            attemptNumber: 1,
            messageParent: false,
        };
        await store.dispatch(
            dastActions.setSourceAndStartWorker({
                source: `<textInput name="t" /><p>$t</p>`,
                flags: { ...defaultFlags, ...flags },
                attempt: { activityId: "act", docId: "doc" },
            }),
        );
        const input = (
            store.getState().dast.flatDastRoot.elements as any[]
        ).find((element) => element?.name === "textInput");
        expect(input).toBeDefined();
        return input.data.props.disabled;
    }

    it("disables the inputs with forceDisable, as DoenetViewer does", async () => {
        expect(await inputDisabled({})).toBeFalsy();
        expect(await inputDisabled(forceFlagsOf({ forceDisable: true }))).toBe(
            true,
        );
    });
});
