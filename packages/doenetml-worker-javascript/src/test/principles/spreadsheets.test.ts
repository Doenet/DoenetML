/**
 * What a `<spreadsheet>` draws (`./spreadsheets.ts`): the descriptions, on
 * props written by hand in the form each core sends them (the JavaScript
 * core's `spreadsheet` element, a grid; the cells core's `tabular`, a
 * table); how a `renders` check of a spreadsheet compares one, and what its
 * form may be; and, end to end on both cores, that a check passes when it
 * states what is drawn and fails, naming what differs, when it doesn't.
 *
 * HyperFormula is not mocked here: the grid's formulas are computed with
 * it, as the JavaScript core's renderer computes them.
 */
import { describe, expect, it, vi } from "vitest";
import type { HeadlessFlatDast, HeadlessFlatDastElement } from "@doenet/utils";
import { CORES, type CoreName } from "../utils/headless-cores";
import { namesLine } from "./namedFailures";
import { runCase } from "./runCase";
import { casesFromMarkdown } from "./specCases";
import {
    columnLabel,
    describeGrid,
    describeSpreadsheet,
    describeTable,
    drawnTexts,
    isSpreadsheetCheck,
    spreadsheetDifferences,
    spreadsheetFailures,
    spreadsheetFieldsProblems,
    type SpreadsheetDescription,
} from "./spreadsheets";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);

function element(
    id: number,
    name: string,
    children: (number | string)[] = [],
    props: Record<string, unknown> = {},
): HeadlessFlatDastElement {
    return {
        type: "element",
        name,
        attributes: {},
        children: children.map((c) =>
            typeof c === "string" ? c : { id: c, annotation: "original" },
        ),
        data: { id, props },
    } as HeadlessFlatDastElement;
}

function flat(elements: HeadlessFlatDastElement[]): HeadlessFlatDast {
    return {
        type: "root",
        children: [{ id: 0, annotation: "original" }],
        elements,
    } as any;
}

/** The JavaScript core's props for a grid of `cells`, defaults as it
 * sends them. */
function gridProps(
    cells: string[][],
    more: Record<string, unknown> = {},
): Record<string, unknown> {
    const flags = cells.map((row) => row.map(() => false));
    return {
        width: { size: 100, isAbsolute: false },
        height: { size: 132, isAbsolute: true },
        columnHeaders: true,
        rowHeaders: true,
        fixedRowsTop: 0,
        fixedColumnsLeft: 0,
        hiddenColumns: [],
        hiddenRows: [],
        hidden: false,
        disabled: false,
        fixed: false,
        cells,
        cellsFixed: flags,
        cellsInHeader: flags,
        ...more,
    };
}

describe("columnLabel", () => {
    it("letters columns as Handsontable does", () => {
        expect([1, 2, 26, 27, 52, 53, 702, 703].map(columnLabel)).toEqual([
            "A",
            "B",
            "Z",
            "AA",
            "AZ",
            "BA",
            "ZZ",
            "AAA",
        ]);
    });
});

describe("drawnTexts", () => {
    it("draws a formula as its value, an error as its code, and other text as written, a quote before = dropped", () => {
        expect(
            drawnTexts([
                ["1", "=A1+1", "=1/0", "'=x"],
                ["=0.1+0.2", "", "x²", "=SUM(A1:B1)"],
            ]),
        ).toEqual([
            ["1", "2", "#DIV/0!", "=x"],
            ["0.3", "", "x²", "3"],
        ]);
    });

    it("draws an empty grid as nothing", () => {
        expect(drawnTexts([])).toEqual([]);
    });
});

describe("describeGrid (the JavaScript core's spreadsheet element)", () => {
    it("describes the grid: its size, every cell, the headers, the default size", () => {
        const d = describeGrid(
            element(
                0,
                "spreadsheet",
                [],
                gridProps([
                    ["1", "=A1*3"],
                    ["", "b"],
                    ["", ""],
                ]),
            ),
        );
        expect(d).toEqual({
            kind: "spreadsheet",
            numRows: 3,
            numColumns: 2,
            rows: [
                ["1", "3"],
                ["", "b"],
                ["", ""],
            ],
            rowHeaders: ["1", "2", "3"],
            columnHeaders: ["A", "B"],
            hiddenRows: [],
            hiddenColumns: [],
            fixedRowsTop: 0,
            fixedColumnsLeft: 0,
            width: "100%",
            height: "132px",
            editable: true,
            fixedCells: [],
            headerCells: [],
        } satisfies SpreadsheetDescription);
    });

    it("leaves out a hidden row and column, the others keeping their labels; a hidden index not in the grid hides nothing", () => {
        const d = describeGrid(
            element(
                0,
                "spreadsheet",
                [],
                gridProps(
                    [
                        ["a", "b", "c"],
                        ["d", "e", "f"],
                        ["g", "h", "i"],
                    ],
                    {
                        hiddenRows: [2, 2, 7, 0.5],
                        hiddenColumns: [3, 1],
                        fixedRowsTop: 1,
                        fixedColumnsLeft: 2,
                        width: { size: 400, isAbsolute: true },
                        height: { size: 50, isAbsolute: false },
                        cellsFixed: [
                            [true, false, false],
                            [false, true, false],
                            [false, false, false],
                        ],
                        cellsInHeader: [
                            [false, true, true],
                            [false, false, false],
                            [false, false, false],
                        ],
                    },
                ),
            ),
        );
        expect(d).toMatchObject({
            numRows: 3,
            numColumns: 3,
            rows: [["b"], ["h"]],
            rowHeaders: ["1", "3"],
            columnHeaders: ["B"],
            hiddenRows: [2],
            hiddenColumns: [1, 3],
            fixedRowsTop: 1,
            fixedColumnsLeft: 2,
            width: "400px",
            height: "50%",
            // A1 is fixed and B2 is, but neither is drawn.
            fixedCells: [],
            headerCells: ["B1"],
        });
    });

    it("draws no headers when they are off, and labels from a list, the rest as with none", () => {
        const d = describeGrid(
            element(
                0,
                "spreadsheet",
                [],
                gridProps([["1", "2"]], {
                    rowHeaders: false,
                    columnHeaders: ["x", "y"],
                }),
            ),
        );
        expect(d.rowHeaders).toBeNull();
        expect(d.columnHeaders).toEqual(["x", "y"]);
        // A list shorter than the grid: Handsontable labels the rest as it
        // would with no list.
        const short = describeGrid(
            element(
                0,
                "spreadsheet",
                [],
                gridProps(
                    [
                        ["1", "2", "3"],
                        ["4", "5", "6"],
                    ],
                    { rowHeaders: ["r"], columnHeaders: ["x"] },
                ),
            ),
        );
        expect(short.rowHeaders).toEqual(["r", "2"]);
        expect(short.columnHeaders).toEqual(["x", "B", "C"]);
    });

    it("is not editable when disabled or fixed, and then lists no fixed cell", () => {
        const fixedA1 = [[true, false]];
        for (const more of [{ disabled: true }, { fixed: true }]) {
            const d = describeGrid(
                element(
                    0,
                    "spreadsheet",
                    [],
                    gridProps([["1", "2"]], { ...more, cellsFixed: fixedA1 }),
                ),
            );
            expect(d.editable).toBe(false);
            expect(d.fixedCells).toEqual([]);
        }
        const d = describeGrid(
            element(
                0,
                "spreadsheet",
                [],
                gridProps([["1", "2"]], { cellsFixed: fixedA1 }),
            ),
        );
        expect(d.editable).toBe(true);
        expect(d.fixedCells).toEqual(["A1"]);
    });

    it("draws nothing for a grid sent with no cells", () => {
        const d = describeGrid(
            element(0, "spreadsheet", [], gridProps([], { cells: [] })),
        );
        expect(d).toMatchObject({
            numRows: 0,
            numColumns: 0,
            rows: [],
            rowHeaders: [],
            columnHeaders: [],
        });
    });
});

describe("describeTable (the cells core's tabular for a spreadsheet)", () => {
    const cell = (
        id: number,
        children: (number | string)[],
        more: Record<string, unknown> = {},
    ) =>
        element(id, "cell", children, {
            bottomBorder: "none",
            colspan: 1,
            endBorder: "none",
            hAlign: "start",
            header: false,
            ...more,
        });
    const row = (id: number, children: number[]) =>
        element(id, "row", children, { startBorder: "none", vAlign: "center" });

    it("describes the rows and cells sent, a cell's span, header cells, with no headers, nothing hidden or fixed, and nothing editable", () => {
        const fd = flat([
            element(0, "tabular", [1, 4], {}),
            row(1, [2, 3]),
            cell(2, ["a"], { colspan: 2, header: true }),
            cell(3, ["=1+2"], { header: true }),
            row(4, [5]),
            cell(5, ["  b  "]),
        ]);
        expect(describeTable(fd, fd.elements[0] as any)).toEqual({
            kind: "spreadsheet",
            numRows: 2,
            numColumns: 3,
            rows: [["a", "=1+2"], ["b"]],
            rowHeaders: null,
            columnHeaders: null,
            hiddenRows: [],
            hiddenColumns: [],
            fixedRowsTop: 0,
            fixedColumnsLeft: 0,
            width: null,
            height: null,
            editable: false,
            fixedCells: [],
            headerCells: ["A1", "C1"],
        } satisfies SpreadsheetDescription);
    });

    it("draws what is sent outside a row as a row, as CSS does: each cell a cell, the content between two cells one cell; and leaves out what is hidden and spaces", () => {
        const fd = flat([
            element(
                0,
                "tabular",
                [1, 2, "\n  ", 3, "text", 4, "x", "y", 6],
                {},
            ),
            cell(1, ["1"]),
            cell(2, ["2"]),
            row(3, [5]),
            cell(4, ["z"]),
            cell(5, ["r"]),
            element(6, "cell", ["gone"], { hidden: true }),
        ]);
        expect(describeTable(fd, fd.elements[0] as any)).toMatchObject({
            numRows: 3,
            numColumns: 3,
            rows: [["1", "2"], ["r"], ["text", "z", "xy"]],
        });
    });

    it("draws a width and a height when sent", () => {
        const fd = flat([
            element(0, "tabular", [], {
                width: { size: 300, isAbsolute: true },
                height: { size: 20, isAbsolute: false },
            }),
        ]);
        expect(describeTable(fd, fd.elements[0] as any)).toMatchObject({
            numRows: 0,
            numColumns: 0,
            width: "300px",
            height: "20%",
        });
    });
});

describe("describeSpreadsheet and spreadsheetFailures", () => {
    it("describes a spreadsheet or a tabular element, and no other", () => {
        const fd = flat([
            element(0, "p", [1, 2]),
            element(1, "spreadsheet", [], gridProps([["1"]])),
            element(2, "tabular", []),
        ]);
        expect(describeSpreadsheet(fd, fd.elements[1] as any)?.rows).toEqual([
            ["1"],
        ]);
        expect(describeSpreadsheet(fd, fd.elements[2] as any)?.rows).toEqual(
            [],
        );
        expect(describeSpreadsheet(fd, fd.elements[0] as any)).toBeNull();
    });

    it("says when the component is not drawn, or drawn as something else", () => {
        const fd = flat([
            element(0, "p", [1, 2]),
            element(1, "spreadsheet", [], { ...gridProps([]), hidden: true }),
            element(2, "text", ["x"]),
        ]);
        const want = { kind: "spreadsheet", numRows: 1 };
        expect(spreadsheetFailures(fd, 1, want)).toEqual([
            "it is not drawn (it is hidden, or inside something hidden)",
        ]);
        expect(spreadsheetFailures(fd, 2, want)).toEqual([
            "it is drawn as a <text>, not as a grid or a table, expected a spreadsheet",
        ]);
        expect(spreadsheetFailures(fd, 0, want)).toEqual([
            "it is drawn as a <p>, not as a grid or a table, expected a spreadsheet",
        ]);
    });

    it("reads a check as a spreadsheet's only when it says kind: spreadsheet", () => {
        expect(isSpreadsheetCheck({ kind: "spreadsheet" })).toBe(true);
        expect(isSpreadsheetCheck({ kind: "tabular", rows: [] })).toBe(false);
        expect(isSpreadsheetCheck({ rows: [] })).toBe(false);
        expect(isSpreadsheetCheck(null)).toBe(false);
    });
});

describe("spreadsheetDifferences", () => {
    const got = describeGrid(
        element(
            0,
            "spreadsheet",
            [],
            gridProps([
                ["1", "x y"],
                ["", ""],
            ]),
        ),
    );

    it("compares only the fields named; a text spaces aside", () => {
        expect(
            spreadsheetDifferences(
                {
                    kind: "spreadsheet",
                    numRows: 2,
                    rows: [
                        ["1", "xy"],
                        ["", ""],
                    ],
                },
                got,
            ),
        ).toEqual([]);
    });

    it("names what differs: a field, the number of rows, a row's number of cells, a cell by its row and column", () => {
        expect(
            spreadsheetDifferences(
                {
                    numColumns: 3,
                    columnHeaders: ["A", "C"],
                    rowHeaders: null,
                    width: "50%",
                    editable: false,
                    headerCells: ["A1"],
                },
                got,
            ),
        ).toEqual([
            "numColumns is 2, expected 3",
            'columnHeaders is ["A","B"], expected ["A","C"]',
            'rowHeaders is ["1","2"], expected null',
            'width is "100%", expected "50%"',
            "editable is true, expected false",
            'headerCells is [], expected ["A1"]',
        ]);
        expect(spreadsheetDifferences({ rows: [["1", "x y"]] }, got)).toEqual([
            "rows: 2 drawn, expected 1",
        ]);
        expect(
            spreadsheetDifferences(
                {
                    rows: [
                        ["2", "x y"],
                        ["", "", ""],
                    ],
                },
                got,
            ),
        ).toEqual([
            'rows[1][1] is "1", expected "2"',
            'rows[2]: 2 cells drawn (["",""]), expected 3',
        ]);
    });
});

describe("spreadsheetFieldsProblems", () => {
    it("accepts every field in its form", () => {
        expect(
            spreadsheetFieldsProblems({
                kind: "spreadsheet",
                numRows: 2,
                numColumns: 2,
                rows: [
                    ["1", "2"],
                    ["", ""],
                ],
                rowHeaders: ["1", "2"],
                columnHeaders: null,
                hiddenRows: [],
                hiddenColumns: [2],
                fixedRowsTop: 1,
                fixedColumnsLeft: 0,
                width: "100%",
                height: null,
                editable: true,
                fixedCells: ["A1", "AB12"],
                headerCells: [],
            }),
        ).toEqual([]);
    });

    it("names each field not in its form", () => {
        expect(
            spreadsheetFieldsProblems({
                kind: "spreadsheet",
                numRow: 2,
                numRows: "2",
                rows: [[1, 2]],
                rowHeaders: [1, 2],
                hiddenRows: [1.5],
                width: "3cm",
                editable: "yes",
                fixedCells: ["a1"],
            }),
        ).toEqual([
            'unknown field "numRow" of a spreadsheet',
            "numRows is not a number",
            'rows is not a list of rows, each a list of texts (quote a number: "1")',
            'rowHeaders is not a list of texts (quote a number: "1"), or null',
            "hiddenRows is not a list of whole numbers",
            'width is not a CSS length in px, % or em, such as "300px" or "100%", or null',
            "editable is not a boolean",
            "fixedCells is not a list of cell addresses, such as B4",
        ]);
    });

    it("refuses a case whose renders check of a spreadsheet is malformed, naming the line", () => {
        const md = [
            "### spreadsheet.x: a statement",
            "",
            "```yaml case",
            "doenetML: <spreadsheet name='s'/>",
            "expect: { renders: { s: { kind: spreadsheet, row: [] } } }",
            "```",
        ].join("\n");
        expect(() => casesFromMarkdown(md, "s.md")).toThrow(
            /s\.md:3: .*renders s: unknown field "row" of a spreadsheet/,
        );
    });
});

/** What each core draws for the document of the end-to-end tests: a grid
 * on the JavaScript core, a table of the rows written on the cells core. */
const DRAWN: Record<CoreName, Record<string, unknown>> = {
    js: {
        kind: "spreadsheet",
        numRows: 3,
        numColumns: 2,
        rows: [
            ["1", "2"],
            ["", ""],
        ],
        rowHeaders: ["1", "3"],
        columnHeaders: ["A", "B"],
        hiddenRows: [2],
        hiddenColumns: [],
        fixedRowsTop: 1,
        width: "300px",
        height: "109px",
        editable: true,
        fixedCells: ["B1"],
        headerCells: [],
    },
    cells: {
        kind: "spreadsheet",
        numRows: 1,
        numColumns: 2,
        rows: [["1", "=A1+1"]],
        rowHeaders: null,
        columnHeaders: null,
        hiddenRows: [],
        hiddenColumns: [],
        fixedRowsTop: 0,
        width: "300px",
        // 40px and 23px a row, as the JavaScript core sizes it.
        height: "109px",
        editable: false,
        fixedCells: [],
        headerCells: [],
    },
};

describe.each(CORES)("renders of a spreadsheet on the %s core", (core) => {
    const doenetML = `
        <spreadsheet name="s" minNumRows="3" minNumColumns="2" hiddenRows="2" fixedRowsTop="1" width="300px">
          <row><cell>1</cell><cell fixed>=A1+1</cell></row>
        </spreadsheet>
        <p name="p">x</p>`;
    const failures = async (renders: Record<string, unknown>) =>
        (await runCase({ doenetML, expect: { renders } as any }, core)).join(
            "\n",
        );

    it("passes when it states what is drawn", { timeout: 60000 }, async () => {
        expect(await failures({ s: DRAWN[core] })).toBe("");
    });

    it(
        "fails, naming what differs, when it doesn't",
        { timeout: 60000 },
        async () => {
            expect(
                await failures({
                    s: {
                        kind: "spreadsheet",
                        numRows: 4,
                        rows: [["1", "3"]],
                    },
                    p: { kind: "spreadsheet" },
                }),
            ).toBe(
                [
                    `after the load: renders s: numRows is ${DRAWN[core].numRows}, expected 4`,
                    core === "js"
                        ? "after the load: renders s: rows: 2 drawn, expected 1"
                        : 'after the load: renders s: rows[1][2] is "=A1+1", expected "3"',
                    "after the load: renders p: it is drawn as a <p>, not as a grid or a table, expected a spreadsheet",
                ].join("\n"),
            );
        },
    );
});

describe("a fails entry naming a spreadsheet's failure line", () => {
    const line =
        'after the load: renders s: rows[2][12] is "=A1+1", expected "3"';

    it("names it by its cell, or by the check and the field", () => {
        expect(namesLine(line, "after the load: renders s: rows[2][12]")).toBe(
            true,
        );
        expect(namesLine(line, "after the load: renders s: rows")).toBe(false);
        expect(namesLine(line, "after the load: renders s:")).toBe(true);
    });
});
