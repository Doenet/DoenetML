/**
 * What a `<spreadsheet>` draws, as the cases check it (`renders` with
 * `kind: spreadsheet`, in `docs/principles/README.md`, "Cases"): one
 * description, the same for every core, made from the props a core sends
 * the spreadsheet's element in its flat DAST (`HeadlessFlatDast`), as
 * `./graphics.ts` describes what a graph draws.
 *
 * Both cores send a `spreadsheet` element, which a renderer draws as a
 * Handsontable grid (the JavaScript core's renderer `spreadsheet.tsx`, the
 * prototype's since the cells core gave a spreadsheet a grid, ADR 0134).
 * The core sends the grid whole: `cells`, one list of texts per row, every
 * row as long as the grid is wide; `rowHeaders` and `columnHeaders`
 * (`true`: the rows numbered from 1, the columns lettered `A`, `B`, … `Z`,
 * `AA`, …; a list: those labels, those past its end as with `true`;
 * `false`: none); `hiddenRows` and `hiddenColumns`, counted from 1;
 * `fixedRowsTop` and `fixedColumnsLeft`; `width` and `height`;
 * `cellsFixed` and `cellsInHeader`, one flag per cell; and `disabled` and
 * `fixed`, either of which makes the whole grid read-only. Its formula
 * engine (HyperFormula, with the settings Handsontable's formulas plugin
 * gives it) draws a cell whose text is a formula (`=A1+1`) as the
 * formula's value, an error as its code (`#DIV/0!`), and any other cell as
 * its text, a `'` before a `=` dropped. A hidden row or column is not
 * drawn, and the others keep their labels (`1`, `3` with row 2 hidden).
 *
 * The cells core sent a `tabular` element for a spreadsheet before it had
 * a grid, which the prototype drew as an HTML table (`tabular.tsx`,
 * `row.tsx`, `cell.tsx`): its `row`s, each with its `cell`s, in the order
 * sent, with no headers, no hidden or fixed rows or columns, and nothing a
 * reader can type into. A cell draws its children, read as `shows` reads
 * them; a header cell (`header`) is drawn as one. What it sends between
 * rows that isn't a row (a cell, text) is drawn by the browser as a row of
 * its own, as CSS draws table cells outside a row: each cell a cell, and
 * the content between two cells one cell. That reading stays for a core
 * that still sends one.
 *
 * Neither core is asked to send the same props as the other: the
 * description says, in the same fields, what is drawn.
 */
import { vi } from "vitest";
import type {
    HeadlessFlatDast,
    HeadlessFlatDastContent,
    HeadlessFlatDastElement,
    HeadlessFlatDastError,
} from "@doenet/utils";
import { canonicalShows, showsOf } from "./shows";
import { elementDrawn } from "./correctness";

/**
 * HyperFormula itself, never a mock of it. Most test files mock
 * `hyperformula` (`__mocks__/hyperformula.ts`, so the JavaScript core's
 * `evaluatedCells` doesn't build a formula engine in every test), the
 * docs-example runners (`src/test/docsExamples/`) and `runCase.test.ts`
 * among them; a mock computes no formula, and a grid read under it would
 * draw nothing true. `vi.importActual` loads the real module whether or not
 * the file that imports this one mocks it, and leaves that file's mock, and
 * so what the core computes there, as it is.
 */
const { HyperFormula } =
    await vi.importActual<typeof import("hyperformula")>("hyperformula");
type HyperFormula = InstanceType<typeof HyperFormula>;

type Element = HeadlessFlatDastElement | HeadlessFlatDastError;

export type SpreadsheetDescription = {
    kind: "spreadsheet";
    /** How many rows and columns the grid has, hidden ones included. */
    numRows: number;
    numColumns: number;
    /** The rows drawn, in order, each the texts of the cells drawn in it:
     * a hidden row or column is left out. In a grid drawn as a table, a
     * row lists the cells it draws, a cell that spans several columns
     * once. */
    rows: string[][];
    /** The labels drawn beside the rows drawn, and above the columns
     * drawn; `null` when none are drawn. */
    rowHeaders: string[] | null;
    columnHeaders: string[] | null;
    /** The rows and columns hidden, counted from 1. */
    hiddenRows: number[];
    hiddenColumns: number[];
    /** How many rows at the top, and columns at the left, stay in view
     * when the grid scrolls. */
    fixedRowsTop: number;
    fixedColumnsLeft: number;
    /** Its width and height as CSS draws them (`100%`, `300px`), `null`
     * when unset. */
    width: string | null;
    height: string | null;
    /** Whether a reader can type into the grid at all. */
    editable: boolean;
    /** Of a grid a reader can type into, the cells drawn they can't, by
     * address (`B4`), row by row; none when the grid isn't editable. */
    fixedCells: string[];
    /** The cells drawn as headers, by address, row by row. */
    headerCells: string[];
};

/** The fields a `renders` check of a spreadsheet may name. */
export const SPREADSHEET_FIELDS = new Set([
    "kind",
    "numRows",
    "numColumns",
    "rows",
    "rowHeaders",
    "columnHeaders",
    "hiddenRows",
    "hiddenColumns",
    "fixedRowsTop",
    "fixedColumnsLeft",
    "width",
    "height",
    "editable",
    "fixedCells",
    "headerCells",
]);

/** Whether the `renders` check `want` is of a spreadsheet: it says
 * `kind: spreadsheet`. Such a check is read by this file alone. */
export function isSpreadsheetCheck(want: unknown): boolean {
    return (
        typeof want === "object" &&
        want !== null &&
        !Array.isArray(want) &&
        (want as Record<string, unknown>).kind === "spreadsheet"
    );
}

function propsOf(element: Element): Record<string, any> {
    return (element.data?.props as Record<string, any> | undefined) ?? {};
}

/** A size as CSS draws it (`sizeToCSS`): in its `unit` (`em`) where one is
 * sent, else `px` when absolute, `%` when not; `null` when unset. */
function sizeOf(sent: unknown): string | null {
    if (sent === null || typeof sent !== "object") return null;
    const { size, isAbsolute, unit } = sent as {
        size: unknown;
        isAbsolute: unknown;
        unit?: unknown;
    };
    if (size === undefined || size === null) return null;
    return `${size}${unit ?? (isAbsolute ? "px" : "%")}`;
}

/** Text as drawn, spaces collapsed. */
function collapsed(text: string): string {
    return text.replace(/\s+/g, " ").trim();
}

/** The label of column `col`, counted from 1, as Handsontable letters it:
 * `A` … `Z`, `AA`, `AB`, …. */
export function columnLabel(col: number): string {
    let label = "";
    for (let n = col; n > 0; n = Math.floor((n - 1) / 26)) {
        label = String.fromCharCode(65 + ((n - 1) % 26)) + label;
    }
    return label;
}

/** The address of the cell at row `row` and column `col`, both counted
 * from 1 (`B4`). */
function address(row: number, col: number): string {
    return `${columnLabel(col)}${row}`;
}

/** The settings Handsontable's formulas plugin builds its engine with
 * (`DEFAULT_SETTINGS` in `handsontable/plugins/formulas/engine/settings`),
 * a license key aside: what the JavaScript core's renderer computes a
 * formula with. */
const ENGINE_SETTINGS = {
    licenseKey: "gpl-v3",
    useArrayArithmetic: true,
    useColumnIndex: false,
    useStats: false,
    evaluateNullToZero: true,
    precisionEpsilon: 1e-13,
    precisionRounding: 14,
    smartRounding: true,
    leapYear1900: false,
    nullDate: { year: 1899, month: 12, day: 30 },
    nullYear: 30,
    dateFormats: ["YYYY-MM-DD"],
    timeFormats: ["hh:mm", "hh:mm:ss", "hh:mm:ss.sss"],
    matchWholeCell: true,
    useRegularExpressions: false,
    useWildcards: true,
    functionArgSeparator: ",",
    thousandSeparator: "",
    decimalSeparator: ".",
    language: "enGB",
};

/** A value as Handsontable's text renderer draws it: nothing for none. */
function drawnValue(value: unknown): string {
    return value === null || value === undefined ? "" : String(value);
}

/** What each cell of the grid `cells` draws in Handsontable with its
 * formula engine: a formula's value (an error's code), any other cell's
 * text, a `'` before a `=` dropped. */
export function drawnTexts(cells: unknown[][]): string[][] {
    const data = cells.map((row) =>
        row.map((c) => (c === null || c === undefined ? null : c)),
    );
    let engine: HyperFormula | null = null;
    try {
        engine = HyperFormula.buildFromArray(data as any, ENGINE_SETTINGS);
    } catch {
        engine = null;
    }
    const texts = data.map((row, r) =>
        row.map((value, c) => {
            const at = { sheet: 0, row: r, col: c };
            const type = engine?.getCellType(at);
            if (engine && type !== "VALUE" && type !== "EMPTY") {
                const computed = engine.getCellValue(at) as unknown;
                return drawnValue(
                    typeof computed === "object" &&
                        computed !== null &&
                        "value" in computed
                        ? (computed as { value: unknown }).value
                        : computed,
                );
            }
            const text = drawnValue(value);
            return text.startsWith("'=") ? text.slice(1) : text;
        }),
    );
    engine?.destroy();
    return texts;
}

/** The rows or columns `sent` hides, counted from 1: those of the `count`
 * there are, each once, in order. */
function hiddenOf(sent: unknown, count: number): number[] {
    if (!Array.isArray(sent)) return [];
    return [
        ...new Set(
            sent.filter(
                (n): n is number => Number.isInteger(n) && n >= 1 && n <= count,
            ),
        ),
    ].sort((a, b) => a - b);
}

/** The labels drawn for the rows or columns `drawn` (counted from 1) by
 * the header setting `sent`; `null` when none are drawn. A list labels
 * those it reaches, and Handsontable labels the rest as with `true`. */
function headersOf(
    sent: unknown,
    drawn: number[],
    label: (n: number) => string,
): string[] | null {
    if (sent === true) return drawn.map(label);
    if (Array.isArray(sent)) {
        return drawn.map((n) =>
            sent[n - 1] === undefined ? label(n) : drawnValue(sent[n - 1]),
        );
    }
    return null;
}

/** What the JavaScript core's `spreadsheet` element draws: a grid. */
export function describeGrid(
    element: HeadlessFlatDastElement,
): SpreadsheetDescription {
    const props = propsOf(element);
    const cells: unknown[][] = Array.isArray(props.cells)
        ? props.cells.map((row: unknown) => (Array.isArray(row) ? row : []))
        : [];
    const numRows = cells.length;
    const numColumns = Math.max(0, ...cells.map((row) => row.length));
    const texts = drawnTexts(cells);
    const hiddenRows = hiddenOf(props.hiddenRows, numRows);
    const hiddenColumns = hiddenOf(props.hiddenColumns, numColumns);
    const shownRows = [...Array(numRows).keys()]
        .map((i) => i + 1)
        .filter((r) => !hiddenRows.includes(r));
    const shownColumns = [...Array(numColumns).keys()]
        .map((i) => i + 1)
        .filter((c) => !hiddenColumns.includes(c));
    const editable = !(props.disabled === true || props.fixed === true);
    const flagged = (flags: unknown): string[] => {
        const out: string[] = [];
        if (!Array.isArray(flags)) return out;
        for (const r of shownRows) {
            for (const c of shownColumns) {
                if (flags[r - 1]?.[c - 1] === true) out.push(address(r, c));
            }
        }
        return out;
    };
    return {
        kind: "spreadsheet",
        numRows,
        numColumns,
        rows: shownRows.map((r) =>
            shownColumns.map((c) => texts[r - 1]?.[c - 1] ?? ""),
        ),
        rowHeaders: headersOf(props.rowHeaders, shownRows, String),
        columnHeaders: headersOf(
            props.columnHeaders,
            shownColumns,
            columnLabel,
        ),
        hiddenRows,
        hiddenColumns,
        fixedRowsTop:
            typeof props.fixedRowsTop === "number" ? props.fixedRowsTop : 0,
        fixedColumnsLeft:
            typeof props.fixedColumnsLeft === "number"
                ? props.fixedColumnsLeft
                : 0,
        width: sizeOf(props.width),
        height: sizeOf(props.height),
        editable,
        fixedCells: editable ? flagged(props.cellsFixed) : [],
        headerCells: flagged(props.cellsInHeader),
    };
}

/** A cell drawn in a table: its text, its span, whether it is a header. */
type TableCell = { text: string; span: number; header: boolean };

function isNamed(element: Element | null, name: string): boolean {
    return element?.type === "element" && element.name === name;
}

/** The children of `element` drawn, each with its element (`null` for
 * text), leaving out what is hidden and text that is only spaces. */
function drawnChildren(
    flatDast: HeadlessFlatDast,
    element: Element,
): { child: HeadlessFlatDastContent; element: Element | null }[] {
    const drawn: { child: HeadlessFlatDastContent; element: Element | null }[] =
        [];
    for (const child of element.children ?? []) {
        if (typeof child === "string") {
            if (child.trim() !== "") drawn.push({ child, element: null });
            continue;
        }
        const el = (flatDast.elements[child.id] ?? null) as Element | null;
        if (el && propsOf(el).hidden === true) continue;
        drawn.push({ child, element: el });
    }
    return drawn;
}

/** What `child` shows, as `shows` reads it. */
function textOf(
    flatDast: HeadlessFlatDast,
    child: HeadlessFlatDastContent,
    element: Element | null,
): string {
    if (typeof child === "string") return child;
    const componentIdx = element?.data?.id;
    return typeof componentIdx === "number"
        ? (showsOf(flatDast, componentIdx) ?? "")
        : "";
}

/** The cells a row of a table draws from `children`: each `cell` a cell,
 * and the content between two cells one cell, as CSS draws it. */
function tableCells(
    flatDast: HeadlessFlatDast,
    children: { child: HeadlessFlatDastContent; element: Element | null }[],
): TableCell[] {
    const cells: TableCell[] = [];
    let loose: string[] | null = null;
    for (const { child, element } of children) {
        if (element && isNamed(element, "cell")) {
            if (loose) {
                cells.push({
                    text: collapsed(loose.join("")),
                    span: 1,
                    header: false,
                });
                loose = null;
            }
            const props = propsOf(element);
            // HTML draws a `colspan` from 1 to 1000.
            const sent = props.colSpan ?? props.colspan;
            const span =
                typeof sent === "number" && sent >= 1
                    ? Math.min(Math.floor(sent), 1000)
                    : 1;
            cells.push({
                text: collapsed(textOf(flatDast, child, element)),
                span,
                header: props.header === true,
            });
        } else {
            (loose ??= []).push(textOf(flatDast, child, element));
        }
    }
    if (loose) {
        cells.push({ text: collapsed(loose.join("")), span: 1, header: false });
    }
    return cells;
}

/** What the cells core's `tabular` element sent for a spreadsheet draws:
 * a table. */
export function describeTable(
    flatDast: HeadlessFlatDast,
    element: HeadlessFlatDastElement,
): SpreadsheetDescription {
    const props = propsOf(element);
    const rows: TableCell[][] = [];
    let loose: { child: HeadlessFlatDastContent; element: Element | null }[] =
        [];
    const endLoose = () => {
        if (loose.length) rows.push(tableCells(flatDast, loose));
        loose = [];
    };
    for (const drawn of drawnChildren(flatDast, element)) {
        if (drawn.element && isNamed(drawn.element, "row")) {
            endLoose();
            rows.push(
                tableCells(flatDast, drawnChildren(flatDast, drawn.element)),
            );
        } else {
            loose.push(drawn);
        }
    }
    endLoose();
    const headerCells: string[] = [];
    let numColumns = 0;
    for (const [r, row] of rows.entries()) {
        let col = 1;
        for (const cell of row) {
            if (cell.header) headerCells.push(address(r + 1, col));
            col += cell.span;
        }
        numColumns = Math.max(numColumns, col - 1);
    }
    return {
        kind: "spreadsheet",
        numRows: rows.length,
        numColumns,
        rows: rows.map((row) => row.map((cell) => cell.text)),
        rowHeaders: null,
        columnHeaders: null,
        hiddenRows: [],
        hiddenColumns: [],
        fixedRowsTop: 0,
        fixedColumnsLeft: 0,
        width: sizeOf(props.width),
        height: sizeOf(props.height),
        editable: false,
        fixedCells: [],
        headerCells,
    };
}

/** What `element` draws for a spreadsheet: a grid (`spreadsheet`) or a
 * table (`tabular`); `null` for any other element. */
export function describeSpreadsheet(
    flatDast: HeadlessFlatDast,
    element: HeadlessFlatDastElement,
): SpreadsheetDescription | null {
    if (element.name === "spreadsheet") return describeGrid(element);
    if (element.name === "tabular") return describeTable(flatDast, element);
    return null;
}

/** How a value of a description is written in a message. */
function written(value: unknown): string {
    return JSON.stringify(value);
}

function aKind(name: string): string {
    return `${/^[aeiou]/i.test(name) ? "an" : "a"} <${name}>`;
}

/** How the rows `got` differ from `want`: how many are drawn, how many
 * cells each draws, and each cell's text, compared as `shows` compares
 * it. */
function rowsDifferences(want: unknown, got: string[][]): string[] {
    if (!Array.isArray(want)) {
        return [`rows is a list of rows, expected ${written(want)}`];
    }
    if (want.length !== got.length) {
        return [`rows: ${got.length} drawn, expected ${want.length}`];
    }
    const differences: string[] = [];
    for (const [r, wantRow] of want.entries()) {
        const gotRow = got[r];
        if (!Array.isArray(wantRow) || wantRow.length !== gotRow.length) {
            differences.push(
                `rows[${r + 1}]: ${gotRow.length} cells drawn (${written(gotRow)}), expected ${Array.isArray(wantRow) ? wantRow.length : written(wantRow)}`,
            );
            continue;
        }
        for (const [c, text] of wantRow.entries()) {
            if (
                typeof text !== "string" ||
                canonicalShows(text) !== canonicalShows(gotRow[c])
            ) {
                differences.push(
                    `rows[${r + 1}][${c + 1}] is ${written(gotRow[c])}, expected ${written(text)}`,
                );
            }
        }
    }
    return differences;
}

/**
 * How `got`, what a spreadsheet draws, differs from `want` in the fields
 * `want` names, each as a sentence (`numRows is 4, expected 3`,
 * `rows[2][1] is "x", expected "y"`); none when every field named
 * matches. `rows` is compared row by row, its length and each row's too,
 * each text as `shows` compares it; every other field as a whole.
 */
export function spreadsheetDifferences(
    want: Record<string, unknown>,
    got: SpreadsheetDescription,
): string[] {
    const differences: string[] = [];
    const gotFields = got as unknown as Record<string, unknown>;
    for (const [field, value] of Object.entries(want)) {
        if (field === "kind") continue;
        if (field === "rows") {
            differences.push(...rowsDifferences(value, got.rows));
            continue;
        }
        if (!(field in gotFields)) {
            differences.push(`a spreadsheet has no ${field}`);
            continue;
        }
        if (written(value) !== written(gotFields[field])) {
            differences.push(
                `${field} is ${written(gotFields[field])}, expected ${written(value)}`,
            );
        }
    }
    return differences;
}

/** What fails of the `renders` check `want` of a spreadsheet, the
 * component `componentIdx`, in `flatDast`, as sentences. */
export function spreadsheetFailures(
    flatDast: HeadlessFlatDast,
    componentIdx: number,
    want: Record<string, unknown>,
): string[] {
    const element = elementDrawn(flatDast, componentIdx);
    if (element === null) {
        return [`it is not drawn (it is hidden, or inside something hidden)`];
    }
    const described = describeSpreadsheet(flatDast, element);
    if (described === null) {
        return [
            `it is drawn as ${aKind(element.name)}, not as a grid or a table, expected a spreadsheet`,
        ];
    }
    return spreadsheetDifferences(want, described);
}

const NUMBER_FIELDS = new Set([
    "numRows",
    "numColumns",
    "fixedRowsTop",
    "fixedColumnsLeft",
]);
const NUMBER_LIST_FIELDS = new Set(["hiddenRows", "hiddenColumns"]);
const HEADER_FIELDS = new Set(["rowHeaders", "columnHeaders"]);
const ADDRESS_FIELDS = new Set(["fixedCells", "headerCells"]);
const SIZE_FIELDS = new Set(["width", "height"]);

const isText = (v: unknown) => typeof v === "string";

/** What is wrong with the form of the fields `fields` of a `renders`
 * check of a spreadsheet (`kind: spreadsheet`), as sentences. */
export function spreadsheetFieldsProblems(
    fields: Record<string, unknown>,
): string[] {
    const problems: string[] = [];
    for (const [field, value] of Object.entries(fields)) {
        if (!SPREADSHEET_FIELDS.has(field)) {
            problems.push(`unknown field "${field}" of a spreadsheet`);
        } else if (NUMBER_FIELDS.has(field)) {
            if (typeof value !== "number") {
                problems.push(`${field} is not a number`);
            }
        } else if (NUMBER_LIST_FIELDS.has(field)) {
            if (
                !Array.isArray(value) ||
                !value.every((n) => Number.isInteger(n))
            ) {
                problems.push(`${field} is not a list of whole numbers`);
            }
        } else if (HEADER_FIELDS.has(field)) {
            if (
                value !== null &&
                !(Array.isArray(value) && value.every(isText))
            ) {
                problems.push(
                    `${field} is not a list of texts (quote a number: "1"), or null`,
                );
            }
        } else if (ADDRESS_FIELDS.has(field)) {
            if (
                !Array.isArray(value) ||
                !value.every(
                    (a) => typeof a === "string" && /^[A-Z]+[1-9]\d*$/.test(a),
                )
            ) {
                problems.push(
                    `${field} is not a list of cell addresses, such as B4`,
                );
            }
        } else if (SIZE_FIELDS.has(field)) {
            if (
                value !== null &&
                !(
                    typeof value === "string" &&
                    /^\d+(\.\d+)?(px|%|em)$/.test(value)
                )
            ) {
                problems.push(
                    `${field} is not a CSS length in px, % or em, such as "300px" or "100%", or null`,
                );
            }
        } else if (field === "editable") {
            if (typeof value !== "boolean") {
                problems.push("editable is not a boolean");
            }
        } else if (field === "rows") {
            if (
                !Array.isArray(value) ||
                !value.every((row) => Array.isArray(row) && row.every(isText))
            ) {
                problems.push(
                    `rows is not a list of rows, each a list of texts (quote a number: "1")`,
                );
            }
        }
    }
    return problems;
}
