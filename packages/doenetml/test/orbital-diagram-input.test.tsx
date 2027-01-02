// @vitest-environment jsdom
/**
 * An `<orbitalDiagramInput>` drawn by the prototype, its actions round-trip
 * through the cells worker (#2923): its buttons add a row, select it, give
 * a box arrows and take them away, and remove the row; typing names a row's
 * subshell. Each click sends the core's action, and what the core sends
 * back is drawn.
 */
vi.hoisted(() => {
    // Drawn as in a browser, so its buttons are drawn.
    process.env.browser = "true";
});
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { dastActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { getComponent } from "../src/renderers/get-component";
import { defaultFlags } from "../src/DoenetML";
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const packages = resolve(__dirname, "../..");
const store = createDoenetStore();
const host = document.createElement("div");
const root = createRoot(host);

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
    store.instance.worker = new CellsCoreWorker() as any;
    await store.dispatch(
        dastActions.setSourceAndStartWorker({
            source: `<orbitalDiagramInput name="od" /><p>$od.value</p>`,
            flags: defaultFlags,
            attempt: {},
        }),
    );
    document.body.appendChild(host);
    await act(async () => {
        root.render(
            <Provider store={store}>
                <Element id={0} ancestors="" annotation="original" />
            </Provider>,
        );
    });
});
afterAll(async () => {
    await act(async () => root.unmount());
    host.remove();
});

/** The diagram's props as the core last sent them. */
function props(): any {
    const elements = store.getState().dast.flatDastRoot.elements as any[];
    return elements.find((e) => e?.name === "orbitalDiagramInput")!.data.props;
}

function button(name: string): HTMLElement {
    const found = host.querySelector<HTMLElement>(`[id^="orbital${name}"]`);
    expect(found, name).toBeTruthy();
    return found!;
}

async function click(element: Element) {
    await act(async () => {
        element.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
}

describe("an orbital diagram input", () => {
    it("draws its buttons and its row", () => {
        for (const name of [
            "addrow",
            "removerow",
            "adduparrow",
            "adddownarrow",
            "removearrow",
        ]) {
            button(name);
        }
        expect(props().rows).toHaveLength(1);
    });

    it("adds a row and a box, gives the box arrows and takes one away, names the row, through the core", async () => {
        await click(button("addrow"));
        await vi.waitFor(() => expect(props().rows).toHaveLength(2));
        expect(host.querySelectorAll('#od [id^="OrbitalRow"]')).toHaveLength(2);

        // Select the top row (drawn first) and give it a box.
        const topRow = () =>
            host.querySelector<HTMLElement>('#od [id^="OrbitalRow"]')!;
        await click(topRow());
        await vi.waitFor(() =>
            expect(props().selectedRowIndex).toBeGreaterThan(0),
        );
        await click(button("addbox"));
        const boxesOf = () => props().rows.map((r: any) => r.boxes);
        await vi.waitFor(() => expect(boxesOf().flat()).toHaveLength(1));

        // Select the box, then add an up and a down arrow.
        await click(topRow().querySelector("svg")!);
        await vi.waitFor(() => expect(props().selectedBoxIndex).toBe(1));
        await click(button("adduparrow"));
        await click(button("adddownarrow"));
        await vi.waitFor(() => expect(boxesOf().flat()).toEqual(["UD"]));
        await click(button("removearrow"));
        await vi.waitFor(() => expect(boxesOf().flat()).toEqual(["U"]));

        // Typing names its subshell.
        const text = topRow().querySelector("input")!;
        await act(async () => {
            const set = Object.getOwnPropertyDescriptor(
                HTMLInputElement.prototype,
                "value",
            )!.set!;
            set.call(text, "2p");
            text.dispatchEvent(new Event("input", { bubbles: true }));
        });
        await vi.waitFor(() =>
            expect(props().rows.map((r: any) => r.orbitalText)).toContain("2p"),
        );

        await click(button("removerow"));
        await vi.waitFor(() => expect(props().rows).toHaveLength(1));
    });

    it("can't have its text typed in when it is fixed (#5826)", async () => {
        const text = () => host.querySelector("input")!;
        expect(text().readOnly).toBe(false);
        const { elements } = store.getState().dast.flatDastRoot as any;
        const node = elements.find(
            (e: any) => e?.name === "orbitalDiagramInput",
        );
        const { component: Input } = getComponent(node);
        const fixed = {
            ...node,
            data: { ...node.data, props: { ...props(), fixed: true } },
        };
        await act(async () => {
            root.render(
                <Provider store={store}>
                    <Input node={fixed} htmlId="od" ancestors="" />
                </Provider>,
            );
        });
        expect(text().readOnly).toBe(true);
        expect(host.querySelector("[id^='orbitaladdrow']")).toBeNull();
    });
});
