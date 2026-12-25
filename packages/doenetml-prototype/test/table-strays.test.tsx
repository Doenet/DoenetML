// @vitest-environment jsdom
/**
 * What a table part holds that it doesn't take (warning w0107) is drawn in
 * a place of its own, so the markup stays a table's: text, a value or an
 * error box in a `<row>` in a cell of its own, and one in a `<tabular>` in
 * a row of its own. Found by the renderer crash audit, as React's nesting
 * warnings (`renderer-crash.audit.tsx`).
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { afterEach, beforeAll, describe, expect, test, vi } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

beforeAll(async () => {
    await initCellsCore(
        readFileSync(
            resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
});

let unmount: (() => void) | undefined;
afterEach(() => {
    unmount?.();
    unmount = undefined;
    vi.restoreAllMocks();
});

/** Draw `source` and return its host and React's console errors. */
async function draw(source: string) {
    const errors: string[] = [];
    vi.spyOn(console, "error").mockImplementation((...args: unknown[]) => {
        errors.push(args.map(String).join(" "));
    });
    const store = createDoenetStore();
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(source)),
    );
    const view = bridge.flatDast();
    store.dispatch(_dastReducerActions._setFlatDastRoot(view));
    const host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    unmount = () => {
        act(() => root.unmount());
        host.remove();
    };
    act(() =>
        root.render(
            <Provider store={store}>
                <Element id={0} ancestors="" annotation="original" />
            </Provider>,
        ),
    );
    return { host, errors };
}

/** Each table's markup: every child of a row a cell, of a body a row. */
function tableMarkup(host: HTMLElement) {
    return [...host.querySelectorAll("tbody")].map((tbody) =>
        [...tbody.childNodes].map((tr) =>
            tr.nodeName === "TR"
                ? [...tr.childNodes].map((td) =>
                      td.nodeName === "TD" || td.nodeName === "TH"
                          ? td.textContent
                          : `not a cell: ${td.nodeName}`,
                  )
                : `not a row: ${tr.nodeName}`,
        ),
    );
}

describe("a table part's strays", () => {
    test("text or a value in a row is drawn in a cell of its own", async () => {
        const { host, errors } = await draw(
            `<tabular><row>loose <cell>A</cell></row><row><sequence from="1" to="2"/></row></tabular>`,
        );
        expect(tableMarkup(host)).toEqual([[["loose ", "A"], ["1, 2"]]]);
        expect(
            errors.filter((e) => /cannot be a child|cannot contain/.test(e)),
        ).toEqual([]);
    });

    test("text or a cell in a tabular is drawn in a row of its own", async () => {
        const { host, errors } = await draw(
            `<tabular>text<row><cell>B</cell></row><cell>C</cell></tabular>`,
        );
        expect(tableMarkup(host)).toEqual([[["text"], ["B"], ["C"]]]);
        expect(
            errors.filter((e) => /cannot be a child|cannot contain/.test(e)),
        ).toEqual([]);
    });

    test("an error box in place of a cell is drawn in a cell of its own", async () => {
        // The core refuses a reference in a cell's hAlign (an error in the
        // cell's place), which the spec reads; the box stays in the table.
        const { host, errors } = await draw(
            `<textInput name="a" prefill="end"/><tabular><row><cell hAlign="$a">A</cell><cell>B</cell></row></tabular>`,
        );
        const [[row]] = tableMarkup(host) as string[][][];
        expect(row).toHaveLength(2);
        expect(row[1]).toBe("B");
        expect(row.filter((c) => String(c).startsWith("not a cell"))).toEqual(
            [],
        );
        expect(
            errors.filter((e) => /cannot be a child|cannot contain/.test(e)),
        ).toEqual([]);
    });

    test("a row or a cell where no tabular holds it is drawn in a table of its own", async () => {
        // Warning w0107; a `<tr>` or `<td>` in a `<div>` is no table.
        const { host, errors } = await draw(
            `<row><cell>A</cell><cell>B</cell></row><cell>C</cell><table><row><cell>D</cell></row></table>`,
        );
        expect(tableMarkup(host)).toEqual([[["A", "B"]], [["C"]], [["D"]]]);
        expect(
            errors.filter((e) => /cannot be a child|cannot contain/.test(e)),
        ).toEqual([]);
    });

    test("a tabular in a cell, and a row in a row, are each a table", async () => {
        const { host, errors } = await draw(
            `<tabular><row><cell><tabular><row><cell>in</cell></row></tabular></cell><cell>out</cell></row><row><row><cell>E</cell></row></row></tabular>`,
        );
        const outer = host.querySelector("tbody")!;
        expect(outer.querySelectorAll(":scope > tr")).toHaveLength(2);
        expect(tableMarkup(host)).toEqual([
            [["in", "out"], ["E"]],
            [["in"]],
            [["E"]],
        ]);
        expect(
            errors.filter((e) => /cannot be a child|cannot contain/.test(e)),
        ).toEqual([]);
    });

    test("a row of cells alone is drawn as it is", async () => {
        const { host } = await draw(
            `<tabular><row><cell>A</cell><cell>B</cell></row></tabular>`,
        );
        expect(tableMarkup(host)).toEqual([[["A", "B"]]]);
    });
});
