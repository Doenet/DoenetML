/**
 * The layout the viewer resolves from the attributes as written (ADR 0089):
 * the core sends a side-by-side's, a tabular's and a division's attributes
 * as the author wrote them, and the renderers fit and inherit them here
 * (ADR 0120, step 5), as the current core's state variables do.
 */
import { describe, expect, it } from "vitest";
import {
    cellLayout,
    colSpanOf,
    divisionBoxed,
    fitPanels,
    MAX_COLSPAN,
    numColumns,
    parseSize,
    rowColumns,
    rowLayout,
    sideBySideLayout,
    tabularLayout,
} from "../src/renderers/doenet/_layout";

describe("sizes", () => {
    it("reads a size as written, any unit but % and em absolute", () => {
        expect(parseSize("40%")).toEqual({ size: 40, isAbsolute: false });
        expect(parseSize(" 2 em")?.size).toBe(200);
        expect(parseSize("1in")).toEqual({ size: 96, isAbsolute: true });
        expect(parseSize("100")).toEqual({ size: 100, isAbsolute: true });
        expect(parseSize("wide")).toBeNull();
        expect(parseSize("1.2.3")).toBeNull();
        expect(parseSize(null)).toBeNull();
    });
});

describe("a side-by-side", () => {
    it("shares what is left of the row", () => {
        expect(fitPanels(2, [30, null], [null, null])).toEqual({
            widths: [30, 70],
            margins: [0, 0],
            gapWidth: 0,
        });
        expect(fitPanels(2, [30, 30], [5, 5])).toEqual({
            widths: [30, 30],
            margins: [5, 5],
            gapWidth: 20,
        });
        // More than the row: scaled to fit.
        expect(fitPanels(2, [100, 100], [null, null]).widths).toEqual([50, 50]);
    });

    it("takes its sbsGroup's widths where it gives none", () => {
        const group = { widths: "30% 70%" };
        expect(sideBySideLayout({}, 2, group, 2).widths).toEqual([30, 70]);
        expect(
            sideBySideLayout({ widths: "50% 50%" }, 2, group, 2).widths,
        ).toEqual([50, 50]);
    });

    it("takes its group's margins and alignments, and fits the rest", () => {
        const group = { margins: "5%", valigns: "bottom" };
        // Each panel 20%, between the group's margins; what is left of the
        // row, the gap between the two.
        const first = sideBySideLayout({ width: "20%" }, 2, group, 2);
        expect(first.widths).toEqual([20, 20]);
        expect(first.margins).toEqual([5, 5]);
        expect(first.gapWidth).toBeCloseTo(40);
        expect(first.valigns).toEqual(["bottom", "top"]);
        const second = sideBySideLayout(
            { widths: "30% 40%", margins: "2% 3%", valign: "Middle" },
            2,
            group,
            2,
        );
        expect(second.widths).toEqual([30, 40]);
        expect(second.margins).toEqual([2, 3]);
        expect(second.gapWidth).toBeCloseTo(20);
        expect(second.valigns).toEqual(["middle", "middle"]);
        // 25 + 25 + 2 × (5 + 5) is 70: what is left goes between them.
        const third = sideBySideLayout(
            { widths: "25% 25%", margins: "5% 5%" },
            2,
        );
        expect(third.gapWidth).toBeCloseTo(30);
    });

    it("reads an alignment that is none as top", () => {
        expect(sideBySideLayout({ valigns: "up bottom" }, 2).valigns).toEqual([
            "top",
            "bottom",
        ]);
    });
});

describe("a tabular", () => {
    const tabular = {
        width: "80%",
        halign: "end",
        topBorder: "minor",
        bottomBorder: "medium",
    };
    const columns = [
        { width: "25%" },
        { halign: "center", endBorder: "major" },
    ];
    const header = { header: "", valign: "top", startBorder: "minor" };
    const second = { halign: "start" };
    const rows = [
        [{}, {}],
        [{ colSpan: "2", bottomBorder: "none" }, {}],
    ];

    it("draws its size, top border and one spec per column", () => {
        expect(tabularLayout(tabular, columns, rows)).toEqual({
            width: { size: 80, isAbsolute: false },
            height: null,
            topBorder: "minor",
            numColumns: 3,
            columnSpecs: [
                {
                    width: { size: 25, isAbsolute: false },
                    halign: null,
                    topBorder: null,
                    endBorder: null,
                },
                {
                    width: null,
                    halign: "center",
                    topBorder: null,
                    endBorder: "major",
                },
                {
                    width: null,
                    halign: null,
                    topBorder: null,
                    endBorder: null,
                },
            ],
        });
        // No `<column>`: no specs, and the whole row's width.
        expect(tabularLayout({}, [], rows)).toMatchObject({
            width: { size: 100, isAbsolute: false },
            topBorder: "none",
            columnSpecs: [],
        });
    });

    it("hands its rows its alignment and borders where they give none", () => {
        expect(rowLayout(header, tabular)).toMatchObject({
            startBorder: "minor",
            valign: "top",
            header: true,
        });
        expect(rowLayout(second, tabular)).toMatchObject({
            startBorder: "none",
            valign: "middle",
            header: false,
        });
    });

    it("hands its cells the alignment and borders they inherit", () => {
        const cell = (c: object, row: object, i: number | null) =>
            cellLayout(c, row, tabular, columns, i);
        expect(cell({}, header, 0)).toEqual({
            columnIndex: 0,
            colSpan: 1,
            bottomBorder: "medium",
            endBorder: "none",
            halign: "end",
            inHeader: true,
        });
        expect(cell({}, header, 1)).toMatchObject({
            bottomBorder: "medium",
            endBorder: "major",
            halign: "center",
        });
        // Spanning both columns: the last one's end border.
        expect(cell(rows[1][0], second, 0)).toMatchObject({
            bottomBorder: "none",
            endBorder: "major",
            colSpan: 2,
            halign: "start",
            inHeader: false,
        });
        expect(cell({}, second, 2)).toMatchObject({
            bottomBorder: "medium",
            endBorder: "none",
            halign: "start",
        });
    });

    it("places each cell after the columns the ones before it span", () => {
        expect(rowColumns(rows[1])).toEqual({ starts: [0, 2], numColumns: 3 });
        expect(numColumns(columns, rows)).toBe(3);
        expect(numColumns(columns.concat(columns), rows)).toBe(4);
    });

    it("clamps a cell's colSpan to a whole number up to HTML's", () => {
        expect(colSpanOf({ colSpan: "3" })).toBe(3);
        expect(colSpanOf({ colSpan: "0" })).toBe(1);
        expect(colSpanOf({ colSpan: "1.5" })).toBe(1);
        expect(colSpanOf({ colSpan: "many" })).toBe(1);
        expect(colSpanOf({ colSpan: "100000" })).toBe(MAX_COLSPAN);
    });

    it("reads a value outside the vocabulary as the default", () => {
        expect(rowLayout({ valign: "up" }, { valign: "bottom" }).valign).toBe(
            "middle",
        );
        expect(rowLayout({}, { valign: "Bottom" }).valign).toBe("bottom");
    });
});

describe("a division's box", () => {
    it("boxes an aside always, a proof as it says", () => {
        expect(divisionBoxed("aside", null, null)).toBe(true);
        expect(divisionBoxed("proof", null, "")).toBe(false);
        expect(divisionBoxed("proof", "", null)).toBe(true);
    });

    it("boxes a section as it says, else as its cascade's boxAll, else by its type", () => {
        expect(divisionBoxed("section", null, null)).toBe(false);
        expect(divisionBoxed("objectives", null, null)).toBe(true);
        expect(divisionBoxed("objectives", "false", null)).toBe(false);
        expect(divisionBoxed("section", null, "")).toBe(true);
        expect(divisionBoxed("section", "false", "")).toBe(false);
        expect(divisionBoxed("section", null, "false")).toBe(false);
    });
});
