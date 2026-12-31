// @vitest-environment jsdom
/**
 * A graph object's label with `maskLabel` has the canvas's color behind
 * it, so it stays legible over an axis or a grid line, as `DoenetViewer`'s
 * (`computeLabelMaskCssStyle`); without it, no background. A masked label
 * is drawn in HTML, as an SVG text has no background. Through the real
 * cells worker.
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
const roots: ReturnType<typeof createRoot>[] = [];

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});
afterAll(async () => {
    for (const root of roots) {
        await act(async () => root.unmount());
    }
});

/** Draw `object` alone in a graph; the JSXGraph label of the first
 * board object of type `elType`. */
async function labelOf(object: string, elType: string): Promise<any> {
    const store = createDoenetStore();
    store.instance.worker = new CellsCoreWorker() as any;
    await store.dispatch(
        dastActions.setSourceAndStartWorker({
            source: `<graph>${object}</graph>`,
            flags: defaultFlags,
            attempt: {},
        }),
    );
    const host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    roots.push(root);
    const before = new Set(Object.keys((JXG as any).boards));
    await act(async () => {
        root.render(
            <Provider store={store}>
                <Element id={0} ancestors="" annotation="original" />
            </Provider>,
        );
    });
    let label: any;
    await vi.waitFor(() => {
        const id = Object.keys((JXG as any).boards).find((k) => !before.has(k));
        const object = (JXG as any).boards[id!]?.objectsList.find(
            (o: any) =>
                o.elType === elType &&
                (elType === "text" ? o.plaintext === "L" : o.label),
        );
        label = elType === "text" ? object : object?.label;
        expect(label).toBeTruthy();
    });
    return label;
}

describe("a masked graph label", () => {
    it("has the canvas's color behind it, drawn in HTML", async () => {
        const label = await labelOf(
            `<point labelIsName name="A" maskLabel>(1,2)</point>`,
            "point",
        );
        expect(label.visProp.display).toBe("html");
        expect(label.visProp.cssstyle).toContain(
            "background-color: var(--canvas)",
        );
    });

    it("stacks by its object's layer", async () => {
        const label = await labelOf(
            `<point labelIsName name="A" maskLabel layer="2">(1,2)</point>`,
            "point",
        );
        expect(label.visProp.cssstyle).toContain("z-index: 11");
    });

    it("masks a segment's label too", async () => {
        const label = await labelOf(
            `<lineSegment endpoints="(0,0) (3,4)" maskLabel><label>s</label></lineSegment>`,
            "segment",
        );
        expect(label.visProp.cssstyle).toContain(
            "background-color: var(--canvas)",
        );
    });

    it("masks a stand-alone label, keeping its text color", async () => {
        const label = await labelOf(
            `<label anchor="(0,0)" maskLabel>L</label>`,
            "text",
        );
        expect(label.visProp.cssstyle).toContain(
            "background-color: var(--canvas)",
        );
        expect(label.visProp.cssstyle).toContain("color: var(--canvasText)");
    });

    it("has no background without maskLabel", async () => {
        const label = await labelOf(
            `<point labelIsName name="A">(1,2)</point>`,
            "point",
        );
        expect(label.visProp.display).toBe("internal");
        expect(label.visProp.cssstyle).toContain(
            "background-color: transparent",
        );
    });
});
