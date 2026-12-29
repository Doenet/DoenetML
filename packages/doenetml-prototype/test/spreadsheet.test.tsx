// @vitest-environment jsdom
/**
 * `<spreadsheet>`, which the cells core sends as a `tabular` for now
 * (#2923), drawn by the prototype from hand-written flat DAST, as the
 * current viewer draws one: a Handsontable grid of its cells, its formulas
 * evaluated, and each edit sent to the core as `onChange`.
 */
// Render as in a browser, where the grid is drawn.
vi.hoisted(() => {
    process.env.browser = "true";
});
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { coreActions } from "../src/state/redux-slices/core";
import { Element } from "../src/renderers";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
// Handsontable watches its size, which jsdom has no observer of.
class NoObserver {
    observe() {}
    unobserve() {}
    disconnect() {}
    takeRecords() {
        return [];
    }
}
(globalThis as any).ResizeObserver ??= NoObserver;
(globalThis as any).IntersectionObserver ??= NoObserver;

const PROPS = {
    cells: [
        ["1", "=A1+1"],
        ["", ""],
    ],
    columnHeaders: true,
    rowHeaders: true,
    fixedRowsTop: 0,
    fixedColumnsLeft: 0,
    hiddenRows: [],
    hiddenColumns: [],
    cellsFixed: [
        [false, false],
        [false, false],
    ],
    cellsInHeader: [
        [true, false],
        [false, false],
    ],
    columnWidths: [null, null],
    width: { size: "100", isAbsolute: false },
    height: null,
    disabled: false,
    fixed: false,
};

describe("spreadsheet", () => {
    it("is a Handsontable grid of its cells, its formulas evaluated", async () => {
        const store = createDoenetStore();
        store.dispatch(
            _dastReducerActions._setFlatDastRoot({
                type: "root",
                children: [{ id: 0, annotation: "original" }],
                elements: [
                    {
                        type: "element",
                        name: "spreadsheet",
                        attributes: {},
                        children: [],
                        data: { id: 0, htmlId: "s", props: PROPS },
                    },
                ],
                warnings: [],
            } as any),
        );
        const sent: any[] = [];
        vi.spyOn(coreActions, "dispatchAction").mockImplementation(((
            action: any,
        ) => {
            sent.push(action);
            return { type: "noop" };
        }) as any);
        const container = document.createElement("div");
        document.body.append(container);
        const root = createRoot(container);
        try {
            await act(async () =>
                root.render(
                    <Provider store={store}>
                        <Element id={0} ancestors="" annotation="original" />
                    </Provider>,
                ),
            );
            await vi.waitFor(
                () =>
                    expect(
                        container.querySelector("#s .handsontable"),
                    ).not.toBeNull(),
                { timeout: 10_000 },
            );
            const cells = () =>
                Array.from(
                    container.querySelectorAll<HTMLElement>(
                        "#s .ht_master tbody td",
                    ),
                ).map((td) => td.textContent);
            await vi.waitFor(() =>
                expect(cells().slice(0, 2)).toEqual(["1", "2"]),
            );
            // A header cell looks and reads as one.
            const a1 = container.querySelector<HTMLElement>(
                "#s .ht_master tbody td",
            )!;
            expect(a1.className).toContain("doenet-spreadsheet-header-cell");
            expect(a1.getAttribute("role")).toBe("columnheader");
        } finally {
            await act(async () => root.unmount());
            container.remove();
            vi.restoreAllMocks();
        }
    }, 30_000);

    it("is drawn from the `tabular` the cells core sends it as", async () => {
        // The props the cells view sends a spreadsheet, as it sends them.
        const VIEW_PROPS = {
            bottomBorder: "none",
            cells: [
                ["2", "=A1*3"],
                ["", ""],
            ],
            cellsInHeader: [
                [false, false],
                [false, false],
            ],
            columnHeaders: true,
            columnSpecs: [],
            columnWidths: [],
            endBorder: "none",
            hAlign: "start",
            height: null,
            hiddenColumns: [],
            hiddenRows: [],
            listItemInlineAlignment: "none",
            numColumns: 2,
            renderInlineForListItem: false,
            rowHeaders: true,
            startBorder: "none",
            topBorder: "none",
            vAlign: "middle",
            width: { isAbsolute: false, size: 100 },
        };
        const store = createDoenetStore();
        store.dispatch(
            _dastReducerActions._setFlatDastRoot({
                type: "root",
                children: [{ id: 0, annotation: "original" }],
                elements: [
                    {
                        type: "element",
                        name: "tabular",
                        attributes: {},
                        children: [],
                        data: { id: 0, htmlId: "s", props: VIEW_PROPS },
                    },
                ],
                warnings: [],
            } as any),
        );
        const container = document.createElement("div");
        document.body.append(container);
        const root = createRoot(container);
        try {
            await act(async () =>
                root.render(
                    <Provider store={store}>
                        <Element id={0} ancestors="" annotation="original" />
                    </Provider>,
                ),
            );
            await vi.waitFor(
                () =>
                    expect(
                        container.querySelector("#s .handsontable"),
                    ).not.toBeNull(),
                { timeout: 10_000 },
            );
            const cells = () =>
                Array.from(
                    container.querySelectorAll<HTMLElement>(
                        "#s .ht_master tbody td",
                    ),
                ).map((td) => td.textContent);
            await vi.waitFor(() =>
                expect(cells().slice(0, 2)).toEqual(["2", "6"]),
            );
            expect(container.querySelector("table[data-tabular]")).toBeNull();
        } finally {
            await act(async () => root.unmount());
            container.remove();
        }
    }, 30_000);
});
