// @vitest-environment jsdom
/**
 * Enter on a focused graph object clicks it, as `DoenetViewer`'s graph
 * objects take it (#2927): what waits on the object's click
 * (`triggerWhenObjectsClicked`) acts, and a switchable point switches.
 * JSXGraph tells an object's handlers of no key, so the board hands them
 * on (`jsxgraph/keys.ts`). Through the real cells worker.
 */
vi.hoisted(() => {
    process.env.browser = "true";
});
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import JXG from "jsxgraph";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { dastActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { defaultFlags } from "../src/DoenetML";
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const packages = resolve(__dirname, "../..");
const store = createDoenetStore();
const host = document.createElement("div");
const root = createRoot(host);

const SOURCE = `<graph name="g">
  <point name="A">(1,2)</point>
  <lineSegment name="s" endpoints="(3,4) (5,6)" />
  <math name="m" anchor="(7,8)">z</math>
  <function name="f">x^2</function>
</graph>
<number name="both">0</number>
<updateValue target="$both" newValue="$both+1" type="number" triggerWhenObjectsClicked="$m $f $A" hide />
<number name="ff">0</number>
<updateValue target="$ff" newValue="$ff+1" type="number" triggerWhenObjectsFocused="$f" hide />
<number name="nA">0</number>
<number name="ns">0</number>
<updateValue target="$nA" newValue="$nA+1" type="number" triggerWhenObjectsClicked="$A" hide />
<updateValue target="$ns" newValue="$ns+1" type="number" triggerWhenObjectsClicked="$s" hide />
<number name="fs">0</number>
<updateValue target="$fs" newValue="$fs+1" type="number" triggerWhenObjectsFocused="$s" hide />
<number name="cm">0</number>
<number name="fm">0</number>
<updateValue target="$cm" newValue="$cm+1" type="number" triggerWhenObjectsClicked="$m" hide />
<updateValue target="$fm" newValue="$fm+1" type="number" triggerWhenObjectsFocused="$m" hide />`;

let board: any;

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
    store.instance.worker = new CellsCoreWorker() as any;
    await store.dispatch(
        dastActions.setSourceAndStartWorker({
            source: SOURCE,
            flags: defaultFlags,
            attempt: {},
        }),
    );
    document.body.appendChild(host);
    const before = new Set(Object.keys((JXG as any).boards));
    await act(async () => {
        root.render(
            <Provider store={store}>
                <Element id={0} ancestors="" annotation="original" />
            </Provider>,
        );
    });
    await vi.waitFor(() => {
        const id = Object.keys((JXG as any).boards).find((k) => !before.has(k));
        board = (JXG as any).boards[id!];
        expect(
            board?.objectsList.some((o: any) => o.elType === "segment"),
        ).toBe(true);
    });
});
afterAll(async () => {
    await act(async () => root.unmount());
    host.remove();
});

/** A number's value, as drawn. */
function value(name: string): string | undefined {
    return host.querySelector(`#${name}`)?.textContent ?? undefined;
}

/** Focus the drawing of the board's first visible `elType`, and press
 * `key` on it. */
async function press(elType: string, key: string) {
    const object = board.objectsList.find(
        (o: any) => o.elType === elType && o.visProp.visible !== false,
    );
    expect(object, elType).toBeTruthy();
    const node = object.rendNode as SVGElement;
    expect(node.id).toBe(`${board.containerObj.id}_${object.id}`);
    await act(async () => {
        node.dispatchEvent(
            new KeyboardEvent("keydown", { key, bubbles: true }),
        );
    });
}

describe("a graph object given Enter", () => {
    it("is clicked: what waits on its click acts", async () => {
        expect(value("nA")).toBe("0");
        await press("point", "Enter");
        await vi.waitFor(() => expect(value("nA")).toBe("1"));

        expect(value("ns")).toBe("0");
        await press("segment", "Enter");
        await vi.waitFor(() => expect(value("ns")).toBe("1"));
        expect(value("nA")).toBe("1");
    });

    it("is not clicked by another key", async () => {
        await press("point", " ");
        await press("point", "a");
        await new Promise((r) => setTimeout(r, 200));
        expect(value("nA")).toBe("1");
    });
});

describe("a graph object pressed", () => {
    it("is focused, once for the segment and its endpoint: what waits on its focus acts (#5903)", async () => {
        expect(value("fs")).toBe("0");
        const segment = board.objectsList.find(
            (o: any) => o.elType === "segment",
        );
        const down = { type: "pointerdown", clientX: 0, clientY: 0 };
        await act(async () => {
            segment.triggerEventHandlers(["down"], [down]);
            segment.point1.triggerEventHandlers(["down"], [down]);
        });
        await vi.waitFor(() => expect(value("fs")).toBe("1"));
        await new Promise((r) => setTimeout(r, 200));
        expect(value("fs")).toBe("1");
    });

    it("is focused, then clicked once let go, a math too (#5903)", async () => {
        const math = board.objectsList.find(
            (o: any) => o.elType === "text" && o.evalVisProp("usemathjax"),
        );
        const down = { type: "pointerdown", clientX: 0, clientY: 0 };
        await act(async () => {
            board.triggerEventHandlers(["down"], [down]);
            math.triggerEventHandlers(["down"], [down]);
        });
        await vi.waitFor(() => expect(value("fm")).toBe("1"));
        expect(value("cm")).toBe("0");
        await act(async () => {
            math.triggerEventHandlers(["up"], [{ ...down, type: "pointerup" }]);
        });
        await vi.waitFor(() => expect(value("cm")).toBe("1"));
        expect(value("fm")).toBe("1");
    });

    it("counts one click on several objects under the pointer once (#3346)", async () => {
        const math = board.objectsList.find(
            (o: any) => o.elType === "text" && o.evalVisProp("usemathjax"),
        );
        const curve = board.objectsList.find((o: any) => o.elType === "curve");
        const point = board.objectsList.find(
            (o: any) => o.elType === "point" && o.visProp.visible !== false,
        );
        const from = Number(value("both"));
        const click = async (timeStamp: number) => {
            const e = { clientX: 0, clientY: 0, timeStamp };
            await act(async () => {
                board.triggerEventHandlers(
                    ["down"],
                    [{ ...e, type: "pointerdown" }],
                );
                const up = { ...e, type: "pointerup" };
                math.triggerEventHandlers(["up"], [up]);
                curve.triggerEventHandlers(["up"], [up]);
                point.triggerEventHandlers(["up"], [up]);
            });
        };
        await click(1000);
        await vi.waitFor(() => expect(value("both")).toBe(`${from + 1}`));
        await new Promise((r) => setTimeout(r, 200));
        expect(value("both")).toBe(`${from + 1}`);
        // Another click is another.
        await click(2000);
        await vi.waitFor(() => expect(value("both")).toBe(`${from + 2}`));
        await new Promise((r) => setTimeout(r, 200));
        expect(value("both")).toBe(`${from + 2}`);
        expect(value("ff")).toBe("0");
        await act(async () => {
            curve.triggerEventHandlers(
                ["down"],
                [{ type: "pointerdown", clientX: 0, clientY: 0 }],
            );
        });
        await vi.waitFor(() => expect(value("ff")).toBe("1"));
    });
});
