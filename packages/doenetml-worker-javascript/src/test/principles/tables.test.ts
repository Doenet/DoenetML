/**
 * What a `<tabular>` and a `<table>` draw (`./tables.ts`): the
 * descriptions, on props written by hand in the form each core sends them;
 * how a `renders` check compares one, and what its form may be; and, end to
 * end on both cores, that a `renders` check of a tabular or a table passes
 * when it states what is drawn and fails, naming what differs, when it
 * doesn't.
 */
import { describe, expect, it, vi } from "vitest";
import type { HeadlessFlatDast, HeadlessFlatDastElement } from "@doenet/utils";
import { CORES } from "../utils/headless-cores";
import { namesLine } from "./namedFailures";
import { runCase } from "./runCase";
import { casesFromMarkdown } from "./specCases";
import {
    describeTable,
    describeTabular,
    tableDifferences,
    tableFieldProblems,
} from "./tables";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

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
        children: children.map((c) => (typeof c === "string" ? c : { id: c })),
        data: { id, props },
    };
}

function flat(elements: HeadlessFlatDastElement[]): HeadlessFlatDast {
    return { type: "root", children: [{ id: 0 }], elements } as any;
}

describe("describeTabular", () => {
    it("describes a tabular from the JavaScript core's props: spans, columns, header cells, an empty cell's text", () => {
        const fd = flat([
            element(0, "tabular", [1, 4], {
                width: { size: 100, isAbsolute: false },
                height: null,
                topBorder: "minor",
                columnSpecs: [
                    {
                        width: { size: 30, isAbsolute: false },
                        topBorder: "major",
                    },
                    { width: null, topBorder: null },
                    { width: null, topBorder: null },
                ],
            }),
            element(1, "row", [2, 3], {
                vAlign: "middle",
                startBorder: "none",
            }),
            element(2, "cell", ["A"], {
                colSpan: 2,
                hAlign: "center",
                bottomBorder: "major",
                endBorder: "major",
                header: true,
                text: "A",
            }),
            element(3, "cell", ["B"], {
                colSpan: 1,
                hAlign: "start",
                bottomBorder: "major",
                endBorder: "none",
                header: true,
                text: "B",
            }),
            element(4, "row", [5, 6], { vAlign: "top", startBorder: "minor" }),
            element(5, "cell", [], { colSpan: 1, header: false, text: "7" }),
            element(6, "cell", [], { colSpan: 1, header: false, text: "" }),
        ]);
        const d = describeTabular(fd, fd.elements[0] as any);
        expect(d).toMatchObject({
            kind: "tabular",
            width: "100%",
            height: null,
            topBorder: "minor",
            numColumns: 3,
            columns: [
                { width: "30%", topBorder: "major" },
                { width: null, topBorder: "none" },
                { width: null, topBorder: "none" },
            ],
            rows: [
                {
                    kind: "row",
                    vAlign: "middle",
                    startBorder: "none",
                    cells: [
                        {
                            kind: "cell",
                            text: "A",
                            col: 1,
                            span: 2,
                            header: true,
                            hAlign: "center",
                            bottomBorder: "major",
                            endBorder: "major",
                        },
                        { kind: "cell", text: "B", col: 3, span: 1 },
                    ],
                },
                {
                    vAlign: "top",
                    startBorder: "minor",
                    cells: [
                        { text: "7", col: 1, header: false },
                        { text: "", col: 2 },
                    ],
                },
            ],
        });
    });

    it("describes a tabular from the cells core's props: colspan, a middle row sent as center, an empty cell with no text", () => {
        const fd = flat([
            element(0, "tabular", [1], {
                width: { size: 300, isAbsolute: true },
                height: { size: 200, isAbsolute: true },
                topBorder: "none",
                columnSpecs: [],
            }),
            element(1, "row", [2, 3], {
                vAlign: "center",
                startBorder: "none",
            }),
            element(2, "cell", ["A"], { colspan: 2, header: false }),
            element(3, "cell", [], { colspan: 1, header: false }),
        ]);
        expect(describeTabular(fd, fd.elements[0] as any)).toMatchObject({
            width: "300px",
            height: "200px",
            numColumns: 3,
            columns: [],
            rows: [
                {
                    vAlign: "middle",
                    cells: [
                        { text: "A", col: 1, span: 2 },
                        { text: "", col: 3, span: 1 },
                    ],
                },
            ],
        });
    });

    it("draws a span as HTML does, from 1 to 1000", () => {
        const fd = flat([
            element(0, "tabular", [1]),
            element(1, "row", [2, 3, 4]),
            element(2, "cell", ["A"], { colSpan: 2000000 }),
            element(3, "cell", ["B"], { colspan: 0 }),
            element(4, "cell", ["C"]),
        ]);
        const d = describeTabular(fd, fd.elements[0] as any);
        expect(d.numColumns).toBe(1002);
        expect(
            (d.rows[0] as any).cells.map((c: any) => [c.col, c.span]),
        ).toEqual([
            [1, 1000],
            [1001, 1],
            [1002, 1],
        ]);
        // The columns drawn reach the end of the last cell's span.
        const last = flat([
            element(0, "tabular", [1]),
            element(1, "row", [2, 3]),
            element(2, "cell", ["A"]),
            element(3, "cell", ["B"], { colspan: 3 }),
        ]);
        expect(describeTabular(last, last.elements[0] as any).numColumns).toBe(
            4,
        );
    });

    it("lists what is drawn between rows or between cells in its place, and leaves out what is hidden and spaces", () => {
        const fd = flat([
            element(0, "tabular", [1, ", ", 4, 5, "\n  ", 6]),
            element(1, "row", [2, ", ", 3]),
            element(2, "cell", ["1"]),
            element(3, "cell", ["2"]),
            element(4, "row", [], { hidden: true }),
            element(5, "p", ["stray"]),
            element(6, "row", []),
        ]);
        const d = describeTabular(fd, fd.elements[0] as any);
        expect(d.rows).toEqual([
            {
                kind: "row",
                vAlign: undefined,
                startBorder: undefined,
                cells: [
                    expect.objectContaining({
                        kind: "cell",
                        text: "1",
                        col: 1,
                    }),
                    { kind: "text", text: "," },
                    expect.objectContaining({
                        kind: "cell",
                        text: "2",
                        col: 2,
                    }),
                ],
            },
            { kind: "text", text: "," },
            { kind: "p", text: "stray" },
            expect.objectContaining({ kind: "row", cells: [] }),
        ]);
    });
});

describe("describeTable", () => {
    const fd = flat([
        element(0, "table", [2], { titlePrefix: "Table 1: ", title: 1 }),
        element(1, "title", ["Data"]),
        element(2, "p", ["x"]),
        element(3, "table", [], { titlePrefix: "Table", title: null }),
        element(4, "table", [], { titlePrefix: "", title: null }),
    ]);

    it("draws its name and number, then its title", () => {
        expect(describeTable(fd, fd.elements[0] as any)).toEqual({
            kind: "table",
            heading: "Table 1: Data",
            title: "Data",
        });
    });

    it("draws its name alone with no title, and nothing with its name suppressed and no title", () => {
        expect(describeTable(fd, fd.elements[3] as any)).toEqual({
            kind: "table",
            heading: "Table",
            title: null,
        });
        expect(describeTable(fd, fd.elements[4] as any).heading).toBe("");
    });
});

describe("tableDifferences", () => {
    const fd = flat([
        element(0, "tabular", [1, ", ", 4]),
        element(1, "row", [2, 3], { vAlign: "middle" }),
        element(2, "cell", ["A"], { colSpan: 1, hAlign: "start" }),
        element(3, "cell", ["B"], { colSpan: 1, hAlign: "end" }),
        element(4, "row", [5]),
        element(5, "cell", ["C"], { colSpan: 1 }),
    ]);
    const got = describeTabular(fd, fd.elements[0] as any);

    it("compares only the fields named, each list's length, and each entry's fields", () => {
        expect(tableDifferences({}, got)).toEqual([]);
        expect(
            tableDifferences(
                {
                    rows: [
                        { cells: [{ text: "A" }, { hAlign: "end" }] },
                        { kind: "text", text: "," },
                        {},
                    ],
                },
                got,
            ),
        ).toEqual([]);
    });

    it("names the path of what differs", () => {
        expect(
            tableDifferences(
                {
                    rows: [
                        { vAlign: "top", cells: [{ hAlign: "center" }, {}] },
                        {},
                        { cells: [{ text: " c " }] },
                    ],
                },
                got,
            ),
        ).toEqual([
            'rows[1].vAlign is "middle", expected "top"',
            'rows[1].cells[1].hAlign is "start", expected "center"',
            'rows[2] is the text ",", expected a row',
            'rows[3].cells[1].text is "C", expected " c "',
        ]);
    });

    it("says how many entries are drawn, and what they are, when the count differs", () => {
        expect(
            tableDifferences({ rows: [{}, {}], columns: [{}] }, got),
        ).toEqual([
            'rows: 3 drawn (a row, the text ",", a row), expected 2',
            "columns: 0 drawn (), expected 1",
        ]);
    });

    it("compares a text spaces aside, and says what a tabular or a table has no field for", () => {
        const table = {
            kind: "table",
            heading: "Table 1: F",
            title: "F",
        } as const;
        expect(tableDifferences({ heading: "Table 1:F" }, table)).toEqual([]);
        expect(tableDifferences({ rows: [], kind: "tabular" }, table)).toEqual([
            "it is drawn as a table, which has no rows",
            "it is drawn as a table, expected a tabular",
        ]);
        expect(tableDifferences({ heading: "x" }, got)).toEqual([
            "it is drawn as a tabular, which has no heading",
        ]);
    });
});

describe("tableFieldProblems", () => {
    it("checks the form of rows, cells and columns", () => {
        expect(
            tableFieldProblems("rows", [
                { cells: [{ col: 1, span: 2, header: true, text: "A" }] },
            ]),
        ).toEqual([]);
        expect(
            tableFieldProblems("rows", [
                { cell: [] },
                { cells: [{ col: "1", header: "yes", width: 3 }] },
                3,
            ]),
        ).toEqual([
            'rows[1]: unknown field "cell"',
            "rows[2].cells[1].col is not a number",
            "rows[2].cells[1].header is not a boolean",
            'rows[2].cells[1]: unknown field "width"',
            "rows[3] is not a mapping",
        ]);
        expect(tableFieldProblems("columns", { width: "3%" })).toEqual([
            "columns is not a list of columns, each a mapping",
        ]);
        expect(tableFieldProblems("numColumns", "3")).toEqual([
            "numColumns is not a number",
        ]);
    });

    it("refuses a case whose renders check of a tabular is malformed, naming the line", () => {
        const md = [
            "### tabular.x: a statement",
            "",
            "```yaml case",
            "doenetML: <tabular name='t'/>",
            "expect: { renders: { t: { rows: [{ cells: [{ colum: 1 }] }] } } }",
            "```",
        ].join("\n");
        expect(() => casesFromMarkdown(md, "t.md")).toThrow(
            /t\.md:3: .*renders t: rows\[1\]\.cells\[1\]: unknown field "colum"/,
        );
    });
});

describe.each(CORES)(
    "renders of a tabular and a table on the %s core",
    (core) => {
        const doenetML = `
        <tabular name="t">
          <column hAlign="end" width="40%"/>
          <row header><cell colSpan="2">A</cell><cell>B</cell></row>
          <row vAlign="top"><cell bottomBorder="minor">C</cell></row>
        </tabular>
        <table name="tb"><title>Data</title><p>x</p></table>`;
        const failures = async (renders: Record<string, unknown>) =>
            (
                await runCase({ doenetML, expect: { renders } as any }, core)
            ).join("\n");

        it(
            "passes when it states what is drawn",
            { timeout: 60000 },
            async () => {
                expect(
                    await failures({
                        t: {
                            kind: "tabular",
                            width: "100%",
                            numColumns: 3,
                            columns: [
                                { width: "40%" },
                                { width: null },
                                { width: null },
                            ],
                            rows: [
                                {
                                    vAlign: "middle",
                                    cells: [
                                        {
                                            text: "A",
                                            col: 1,
                                            span: 2,
                                            header: true,
                                            hAlign: "end",
                                        },
                                        {
                                            text: "B",
                                            col: 3,
                                            header: true,
                                            hAlign: "start",
                                        },
                                    ],
                                },
                                {
                                    vAlign: "top",
                                    cells: [
                                        {
                                            text: "C",
                                            header: false,
                                            bottomBorder: "minor",
                                            hAlign: "end",
                                        },
                                    ],
                                },
                            ],
                        },
                        tb: {
                            kind: "table",
                            heading: "Table 1: Data",
                            title: "Data",
                        },
                    }),
                ).toBe("");
            },
        );

        it(
            "fails, naming what differs, when it doesn't",
            { timeout: 60000 },
            async () => {
                expect(
                    await failures({
                        t: {
                            rows: [
                                { cells: [{ span: 1 }, {}] },
                                { vAlign: "bottom" },
                            ],
                        },
                        tb: { heading: "Table 2: Data" },
                    }),
                ).toBe(
                    [
                        "after the load: renders t: rows[1].cells[1].span is 2, expected 1",
                        'after the load: renders t: rows[2].vAlign is "top", expected "bottom"',
                        'after the load: renders tb: heading is "Table 1: Data", expected "Table 2: Data"',
                    ].join("\n"),
                );
                expect(await failures({ t: { rows: [{}] } })).toBe(
                    "after the load: renders t: rows: 2 drawn (a row, a row), expected 1",
                );
            },
        );
    },
);

describe("a fails entry naming a tabular's failure line", () => {
    const line =
        'after the load: renders t: rows[1].cells[12].hAlign is "start", expected "end"';
    const count =
        'after the load: renders t: rows: 3 drawn (a row, the text ",", a row), expected 2';

    it("names it by its path, to the field", () => {
        expect(
            namesLine(
                line,
                "after the load: renders t: rows[1].cells[12].hAlign",
            ),
        ).toBe(true);
        expect(namesLine(count, "after the load: renders t: rows:")).toBe(true);
    });

    it("doesn't name it by a path cut short, or by another entry's index", () => {
        expect(namesLine(line, "after the load: renders t: rows[1]")).toBe(
            false,
        );
        expect(
            namesLine(line, "after the load: renders t: rows[1].cells[1]"),
        ).toBe(false);
        expect(namesLine(line, "after the load: renders t: rows")).toBe(false);
        expect(namesLine(count, "after the load: renders t: rows[1]")).toBe(
            false,
        );
    });
});
