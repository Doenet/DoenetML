// @vitest-environment jsdom
/**
 * The layout containers drawn through the cells core (ADR 0089): the core
 * sends their attributes as written, and the renderers resolve them
 * (`_layout.ts`), reading an `<sbsGroup>`'s from the store and handing a
 * tabular's to its rows and cells.
 */
import "../src/index";
import React from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { renderToString } from "react-dom/server";
import { Provider } from "react-redux";
import { beforeAll, describe, expect, it } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { store } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import {
    initCellsCore,
    loadCellsDocument,
} from "../../doenetml-worker/src/cells/loadCellsCore";

const packages = resolve(__dirname, "../..");

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

/** The page `source` draws, as a document fragment. */
async function render(source: string) {
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(source)),
    );
    const root = bridge.flatDast() as unknown as {
        children: { id: number }[];
    };
    store.dispatch(_dastReducerActions._setFlatDastRoot(root as any));
    const html = renderToString(
        <Provider store={store}>
            <Element
                id={root.children[0].id}
                ancestors=""
                annotation="original"
            />
        </Provider>,
    );
    const page = document.createElement("div");
    page.innerHTML = html;
    return page;
}

/** The page a flat DAST of `elements` draws, its root element first. */
function renderElements(elements: unknown[]) {
    store.dispatch(
        _dastReducerActions._setFlatDastRoot({
            type: "root",
            children: [{ id: 0, annotation: "original" }],
            elements,
        } as any),
    );
    const page = document.createElement("div");
    page.innerHTML = renderToString(
        <Provider store={store}>
            <Element id={0} ancestors="" annotation="original" />
        </Provider>,
    );
    return page;
}

/** An element of a hand-made flat DAST. */
function el(id: number, name: string, props: object, children: number[] = []) {
    return {
        type: "element",
        name,
        children: children.map((c) => ({ id: c, annotation: "original" })),
        data: { id, props },
    };
}

describe("the JavaScript core's layout, sent resolved", () => {
    it("draws a division boxed as it says", () => {
        const page = renderElements([
            el(0, "division", {
                divisionType: "section",
                boxed: true,
                collapsible: false,
                open: true,
                title: null,
                titlePrefix: "",
                codeNumber: "",
                xrefLabel: { label: "Section" },
            }),
        ]);
        expect(page.querySelector(".division")!.classList).toContain("boxed");
    });

    it("draws a side-by-side, a tabular, its rows and cells as resolved", () => {
        const page = renderElements([
            el(0, "document", {}, [1, 4]),
            el(
                1,
                "sideBySide",
                {
                    widths: [30, 60],
                    margins: [0, 0],
                    gapWidth: 10,
                    vAligns: ["bottom", "top"],
                },
                [2, 3],
            ),
            el(2, "p", {}),
            el(3, "p", {}),
            el(
                4,
                "tabular",
                { width: { size: 50, isAbsolute: false }, topBorder: "minor" },
                [5],
            ),
            el(5, "row", { startBorder: "minor", vAlign: "top" }, [6]),
            el(6, "cell", {
                bottomBorder: "major",
                endBorder: "none",
                colSpan: 2,
                hAlign: "center",
                header: true,
            }),
        ]);
        const panels = [...page.querySelector(".side-by-side")!.children].map(
            (p) => (p as HTMLElement).style,
        );
        expect(panels.map((p) => p.flex)).toEqual(["0 0 30%", "0 0 60%"]);
        expect(panels[0].alignSelf).toBe("flex-end");
        const table = page.querySelector("table")!;
        expect(table.style.width).toBe("50%");
        expect(table.classList).toContain("border-top-minor");
        expect([...page.querySelector("tr")!.classList]).toEqual([
            "border-inline-start-minor",
            "vertical-align-top",
        ]);
        const cell = page.querySelector("th")!;
        expect(cell.getAttribute("colspan")).toBe("2");
        expect([...cell.classList]).toEqual([
            "border-bottom-major",
            "border-inline-end-none",
            "text-align-center",
        ]);
    });
});

describe("the layout containers", () => {
    it("draws a side-by-side's panels with its group's widths and margins", async () => {
        const page = await render(`<sbsGroup widths="30% 70%" margins="5%">
<sideBySide><p>a</p><p>b</p></sideBySide>
<sideBySide widths="20% 40%"><p>c</p><p>d</p></sideBySide>
</sbsGroup>`);
        const rows = [...page.querySelectorAll(".side-by-side")];
        expect(rows).toHaveLength(2);
        const panels = (row: Element) =>
            [...row.children].map((p) => (p as HTMLElement).style);
        // 30 + 70 + 2 × 2 × 5 is more than the row: scaled to fit.
        const [a, b] = panels(rows[0]);
        expect(parseFloat(a.flex.split(" ")[2])).toBeCloseTo((30 * 100) / 120);
        expect(parseFloat(b.flex.split(" ")[2])).toBeCloseTo((70 * 100) / 120);
        // Its own widths, the group's margins, and the rest between them.
        const [c, d] = panels(rows[1]);
        expect(c.flex).toBe("0 0 20%");
        expect(d.flex).toBe("0 0 40%");
        expect(c.marginInlineStart).toBe("5%");
        expect(c.marginInlineEnd).toBe("15%");
    });

    it("finds a group's side-by-sides through a group and a repeat", async () => {
        const page = await render(`<sbsGroup widths="30% 70%">
<group><sideBySide><p>a</p><p>b</p></sideBySide></group>
<repeatForSequence length="1"><sideBySide><p>c</p><p>d</p></sideBySide></repeatForSequence>
</sbsGroup>`);
        const rows = [...page.querySelectorAll(".side-by-side")];
        expect(rows).toHaveLength(2);
        for (const row of rows) {
            expect(
                [...row.children].map((p) => (p as HTMLElement).style.flex),
            ).toEqual(["0 0 30%", "0 0 70%"]);
        }
    });

    it("hands a tabular's alignment and borders to its rows and cells", async () => {
        const page =
            await render(`<tabular width="80%" halign="end" topBorder="minor" bottomBorder="medium">
<column width="25%"/><column halign="center" endBorder="major"/>
<row header valign="top" startBorder="minor"><cell>A</cell><cell>B</cell></row>
<row halign="start"><cell colSpan="2" bottomBorder="none">C</cell><cell>D</cell></row>
</tabular>`);
        const table = page.querySelector("table")!;
        expect(table.style.width).toBe("80%");
        expect(table.classList).toContain("border-top-minor");
        expect(
            [...table.querySelectorAll("col")].map((c) => c.style.width),
        ).toEqual(["25%", "", ""]);
        const [header, second] = [...table.querySelectorAll("tr")];
        expect([...header.classList]).toEqual([
            "border-inline-start-minor",
            "vertical-align-top",
        ]);
        expect([...second.classList]).toContain("vertical-align-center");
        const [a, b] = [...header.children];
        expect(a.tagName).toBe("TH");
        expect([...a.classList]).toEqual([
            "border-bottom-medium",
            "border-inline-end-none",
            "text-align-end",
        ]);
        expect([...b.classList]).toEqual([
            "border-bottom-medium",
            "border-inline-end-major",
            "text-align-center",
        ]);
        const [c, d] = [...second.children];
        expect(c.tagName).toBe("TD");
        expect(c.getAttribute("colspan")).toBe("2");
        // Spanning both columns: the last one's end border.
        expect([...c.classList]).toEqual([
            "border-bottom-none",
            "border-inline-end-major",
            "text-align-start",
        ]);
        expect([...d.classList]).toContain("border-inline-end-none");
    });

    it("boxes a division as it says, else as its cascade's boxAll, else by its type", async () => {
        const page =
            await render(`<section><objectives><p>learn</p></objectives>
<objectives boxed="false"><p>more</p></objectives>
<proof boxed startOpen><p>Clear.</p></proof>
<cascade boxAll><section><p>One</p></section><section boxed="false"><p>Two</p></section></cascade>
</section>`);
        // Each division by its heading, and whether it is drawn boxed.
        const boxed = [...page.querySelectorAll(".division")].map((e) => [
            e.querySelector(":scope > summary .title-prefix")?.textContent,
            e.classList.contains("boxed"),
        ]);
        expect(boxed).toEqual([
            ["Section 1.", false],
            ["Objectives 1.", true],
            ["Objectives 2.", false],
            ["Proof", true],
            ["Section 1.3.", true],
            ["Section 1.4.", false],
        ]);
    });
});
