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
    type TableDescription,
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
            tabular: null,
            caption: null,
            content: ['a p "x"'],
        });
    });

    it("draws its name alone with no title, and nothing with its name suppressed and no title", () => {
        expect(describeTable(fd, fd.elements[3] as any)).toEqual({
            kind: "table",
            heading: "Table",
            title: null,
            tabular: null,
            caption: null,
            content: [],
        });
        expect(describeTable(fd, fd.elements[4] as any).heading).toBe("");
    });

    it("describes the tabular and the caption in its content, from the JavaScript core's props", () => {
        // The title is named by id, not sent among the children.
        const js = flat([
            element(0, "table", [3, 4], { titlePrefix: "Table 1: ", title: 1 }),
            element(1, "title", ["F"]),
            element(2, "p", ["unused"]),
            element(3, "caption", ["Cap"], { hidden: false }),
            element(4, "tabular", [5], {
                width: { size: 100, isAbsolute: false },
                height: null,
            }),
            element(5, "row", [6], { vAlign: "middle" }),
            element(6, "cell", ["A"], { colSpan: 1, text: "A" }),
        ]);
        const got = describeTable(js, js.elements[0] as any);
        expect(got.caption).toBe("Cap");
        expect(got.content).toEqual(['a caption "Cap"', "a tabular"]);
        expect(got.tabular).toMatchObject({
            kind: "tabular",
            numColumns: 1,
            rows: [{ kind: "row", cells: [{ text: "A", col: 1 }] }],
        });
    });

    it("gives no tabular when the rows are drawn bare, as both cores send rows written in a table, nor with several; and no caption with none, or several", () => {
        // The cells core's props: `colspan`, a middle row sent as center.
        const cells = flat([
            element(0, "table", [2, 4], { titlePrefix: "Table 1: ", title: 1 }),
            element(1, "title", ["F"]),
            element(2, "row", [3], { vAlign: "center" }),
            element(3, "cell", ["A"], { colspan: 1 }),
            element(4, "row", [5], { vAlign: "center" }),
            element(5, "cell", ["B"], { colspan: 1 }),
            element(6, "table", [7, 8, 9, 10], { title: null }),
            element(7, "tabular", []),
            element(8, "caption", ["a"]),
            element(9, "tabular", []),
            element(10, "caption", ["b"]),
            element(11, "table", [12], { title: null }),
            element(12, "caption", ["hidden"], { hidden: true }),
        ]);
        expect(describeTable(cells, cells.elements[0] as any)).toEqual({
            kind: "table",
            heading: "Table 1: F",
            title: "F",
            tabular: null,
            caption: null,
            content: ["a row", "a row"],
        });
        const several = describeTable(cells, cells.elements[6] as any);
        expect(several.tabular).toBe(null);
        expect(several.caption).toBe(null);
        expect(several.content).toEqual([
            "a tabular",
            'a caption "a"',
            "a tabular",
            'a caption "b"',
        ]);
        expect(describeTable(cells, cells.elements[11] as any).content).toEqual(
            [],
        );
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

describe("tableDifferences of a table's tabular and caption", () => {
    const fd = flat([
        element(0, "tabular", [1]),
        element(1, "row", [2]),
        element(2, "cell", ["A"], { colSpan: 1 }),
    ]);
    const tabular = describeTabular(fd, fd.elements[0] as any);
    const table = (
        content: string[],
        drawn: { tabular?: boolean; caption?: string } = {},
    ): TableDescription => ({
        kind: "table",
        heading: "Table 1: F",
        title: "F",
        tabular: drawn.tabular ? tabular : null,
        caption: drawn.caption ?? null,
        content,
    });

    it("compares the tabular drawn as a named tabular, and the caption as a text", () => {
        const got = table(['a caption "Cap"', "a tabular"], {
            tabular: true,
            caption: "Cap",
        });
        expect(
            tableDifferences(
                {
                    caption: " Cap ",
                    tabular: {
                        numColumns: 1,
                        rows: [{ cells: [{ text: "A" }] }],
                    },
                },
                got,
            ),
        ).toEqual([]);
        expect(
            tableDifferences(
                {
                    caption: "Other",
                    tabular: {
                        numColumns: 2,
                        rows: [{ cells: [{ text: "B" }] }, {}],
                        heading: "x",
                    },
                },
                got,
            ),
        ).toEqual([
            'caption is "Cap", expected "Other"',
            "tabular.numColumns is 1, expected 2",
            "tabular.rows: 1 drawn (a row), expected 2",
            "tabular: it is drawn as a tabular, which has no heading",
        ]);
        expect(tableDifferences({ tabular: null, caption: null }, got)).toEqual(
            [
                'tabular: a tabular is drawn, expected none (it draws a caption "Cap", a tabular)',
                'caption: a caption is drawn, expected none (it draws a caption "Cap", a tabular)',
            ],
        );
    });

    it("says what the content draws when it draws no tabular or caption, or several", () => {
        // A core that drew the rows written in a table bare.
        expect(
            tableDifferences(
                { tabular: { rows: [{}, {}] }, caption: "Cap" },
                table(["a row", "a row"]),
            ),
        ).toEqual([
            "tabular: no tabular drawn, expected one (it draws a row, a row)",
            "caption: no caption drawn, expected one (it draws a row, a row)",
        ]);
        expect(
            tableDifferences(
                { tabular: {}, caption: "a" },
                table([
                    "a tabular",
                    'a caption "a"',
                    "a tabular",
                    'a caption "b"',
                ]),
            ),
        ).toEqual([
            'tabular: 2 tabulars drawn, expected one (it draws a tabular, a caption "a", a tabular, a caption "b")',
            'caption: 2 captions drawn, expected one (it draws a tabular, a caption "a", a tabular, a caption "b")',
        ]);
        expect(tableDifferences({ tabular: null }, table([]))).toEqual([]);
        expect(tableDifferences({ tabular: {} }, table([]))).toEqual([
            "tabular: no tabular drawn, expected one (its content is empty)",
        ]);
        expect(tableDifferences({ caption: "x" }, tabular)).toEqual([
            "it is drawn as a tabular, which has no caption",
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

    it("checks the form of a table's tabular and caption", () => {
        expect(
            tableFieldProblems("tabular", {
                numColumns: 2,
                rows: [{ cells: [{ text: "A" }] }],
            }),
        ).toEqual([]);
        expect(tableFieldProblems("tabular", null)).toEqual([]);
        expect(tableFieldProblems("caption", null)).toEqual([]);
        expect(tableFieldProblems("caption", "Cap")).toEqual([]);
        expect(
            tableFieldProblems("tabular", {
                kind: "table",
                numColumns: "2",
                rows: [{ cels: [] }],
                heading: "x",
            }),
        ).toEqual([
            'tabular.kind is not "tabular"',
            "tabular.numColumns is not a number",
            'tabular.rows[1]: unknown field "cels"',
            'tabular: unknown field "heading"',
        ]);
        expect(tableFieldProblems("tabular", [])).toEqual([
            "tabular is not a mapping, or null",
        ]);
        expect(tableFieldProblems("caption", 3)).toEqual([
            "caption is not a text, or null",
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
        <table name="tb"><title>Data</title><p>x</p></table>
        <table name="tc"><caption>Cap</caption><tabular><row><cell>D</cell><cell>E</cell></row></tabular></table>`;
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
                            tabular: null,
                            caption: null,
                        },
                        tc: {
                            heading: "Table 2",
                            title: null,
                            caption: "Cap",
                            tabular: {
                                numColumns: 2,
                                rows: [
                                    {
                                        cells: [
                                            { text: "D", col: 1 },
                                            { text: "E", col: 2 },
                                        ],
                                    },
                                ],
                            },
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
                expect(
                    await failures({
                        tb: { tabular: { numColumns: 1 }, caption: "Cap" },
                        tc: {
                            caption: "Other",
                            tabular: { rows: [{ cells: [{}, { text: "F" }] }] },
                        },
                    }),
                ).toBe(
                    [
                        'after the load: renders tb: tabular: no tabular drawn, expected one (it draws a p "x")',
                        'after the load: renders tb: caption: no caption drawn, expected one (it draws a p "x")',
                        'after the load: renders tc: caption is "Cap", expected "Other"',
                        'after the load: renders tc: tabular.rows[1].cells[2].text is "E", expected "F"',
                    ].join("\n"),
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
