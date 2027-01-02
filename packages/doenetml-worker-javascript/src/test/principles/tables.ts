/**
 * What a `<tabular>` and a `<table>` draw, as the cases check it (`renders`
 * in `docs/principles/README.md`, "Cases"): one description per drawn
 * tabular or table, the same for every core, made from the props a core
 * sends their elements in its flat DAST (`HeadlessCore.getFlatDast`), as
 * `./graphics.ts` describes what a graph draws.
 *
 * A tabular is drawn as an HTML table (`tabular.tsx`, `row.tsx` and
 * `cell.tsx`, the JavaScript core's renderers and the prototype's): its
 * width, height and top border; one `<col>` per column the core sends in
 * `columnSpecs`, with its width and top border (a column's alignment and
 * end border are drawn on its cells, which the cores send them on); then
 * its rows, each with its vertical alignment and start border, and each
 * row's cells, each a `th` in a header row and a `td` otherwise, with its
 * span, alignment, bottom border and end border. A cell is drawn in the
 * column after the last one the cell before it covers, as HTML places it,
 * and covers its span as HTML draws a `colspan`: from 1 to 1000.
 * What a cell draws is its children, read as `shows` reads them; one with
 * none draws the `text` its core sends, as the JavaScript core's renderer
 * does (an empty cell's `prefill`), and nothing when it sends none.
 *
 * The cores spell some of this differently, and the renderers draw it the
 * same: a cell's span is `colSpan` on the JavaScript core and `colspan` on
 * the cells core; a row's middle alignment is `middle` on the JavaScript
 * core and `center` on the cells core, whose renderer draws `center` as
 * CSS `vertical-align: middle`. Both are read as one.
 *
 * What a core draws in a tabular or a row that isn't a row or a cell (text
 * between rows, such as the commas of a list, an element, an error box) is
 * listed in its place, by what it is, so that a case expecting rows and
 * cells there sees it.
 *
 * A table is drawn as a heading, its `titlePrefix` (its name and number,
 * with the separator before a title, as the core composes them), then its
 * title, from the title element the core names by id in `title`; then its
 * content, its children in order (`table.tsx`, the JavaScript core's
 * renderer and the prototype's). Neither core sends the title among the
 * children, and neither renderer draws a `<caption>` anywhere but in its
 * place in the content. Of the content, a description gives the tabular it
 * draws, when it draws exactly one, and the text of the caption it draws,
 * when it draws exactly one, so that a case can check that rows are drawn
 * in a tabular and a caption beside it, not as a row; and it lists every
 * entry of the content by what it is (`a tabular`, `a row`, `a caption
 * "Cap"`), for the message when there is none, or several.
 */
import type {
    HeadlessFlatDast,
    HeadlessFlatDastContent,
    HeadlessFlatDastElement,
    HeadlessFlatDastError,
} from "@doenet/utils";
import { canonicalShows, showsOfElement } from "./shows";

type Element = HeadlessFlatDastElement | HeadlessFlatDastError;

/** Something drawn in a tabular where a row would be, or in a row where a
 * cell would be, that is neither: text (`kind: text`), an error box
 * (`kind: error`), or an element (its name, `kind: p`). */
export type OtherDrawn = { kind: string; text: string };

export type CellDescription = {
    kind: "cell";
    /** What it draws, as `shows` reads it, spaces collapsed. */
    text: string;
    /** The column it starts in, counted from 1. */
    col: number;
    /** How many columns it covers. */
    span: number;
    /** Whether it is drawn as a header cell (`th`). */
    header: boolean;
    hAlign: string | undefined;
    bottomBorder: string | undefined;
    endBorder: string | undefined;
};

export type RowDescription = {
    kind: "row";
    vAlign: string | undefined;
    startBorder: string | undefined;
    cells: (CellDescription | OtherDrawn)[];
};

export type ColumnDescription = {
    /** Its width as CSS draws it (`30%`, `200px`), `null` when unset. */
    width: string | null;
    topBorder: string;
};

export type TabularDescription = {
    kind: "tabular";
    /** Its width and height as CSS draws them (`100%`, `300px`), `null`
     * when unset. */
    width: string | null;
    height: string | null;
    topBorder: string | undefined;
    /** How many columns are drawn: the furthest a row reaches, or the
     * number of `<col>`s, whichever is larger. */
    numColumns: number;
    columns: ColumnDescription[];
    rows: (RowDescription | OtherDrawn)[];
};

export type TableDescription = {
    kind: "table";
    /** What its heading draws: its name and number, then its title. */
    heading: string;
    /** Its title as drawn, `null` when it has none. */
    title: string | null;
    /** The tabular drawn in its content, described as a named tabular is;
     * `null` when it draws none, or more than one. */
    tabular: TabularDescription | null;
    /** The text of the `<caption>` drawn in its content (not in a
     * tabular), as `shows` reads it; `null` when it draws none, or more than
     * one. */
    caption: string | null;
    /** What its content draws, each entry by what it is (`a tabular`, `a
     * row`, `a caption "Cap"`, `the text ","`): not a field a case names,
     * but what a message says is drawn when `tabular` or `caption` is
     * `null`. */
    content: string[];
};

export type TableLikeDescription = TabularDescription | TableDescription;

/** The fields a `renders` check may name for a tabular, a table, a row in
 * `rows`, a cell in `cells` and a column in `columns`. */
export const TABULAR_FIELDS = new Set([
    "kind",
    "width",
    "height",
    "topBorder",
    "numColumns",
    "columns",
    "rows",
]);
export const TABLE_FIELDS = new Set([
    "kind",
    "heading",
    "title",
    "tabular",
    "caption",
]);
export const ROW_FIELDS = new Set([
    "kind",
    "text",
    "vAlign",
    "startBorder",
    "cells",
]);
export const CELL_FIELDS = new Set([
    "kind",
    "text",
    "col",
    "span",
    "header",
    "hAlign",
    "bottomBorder",
    "endBorder",
]);
export const COLUMN_FIELDS = new Set(["width", "topBorder"]);
/** Every field a `renders` check of a tabular or a table may name. */
export const TABLE_RENDERS_FIELDS = new Set([
    ...TABULAR_FIELDS,
    ...TABLE_FIELDS,
]);

/** The element names this file describes. */
export const TABLE_KINDS = new Set(["tabular", "table"]);

function propsOf(element: Element): Record<string, any> {
    return (element.data?.props as Record<string, any> | undefined) ?? {};
}

function isError(element: Element): boolean {
    return (
        element.type === "error" ||
        (element.type === "element" && element.name === "_error")
    );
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

/** A row's vertical alignment as drawn: `center`, which the prototype's
 * renderer draws as `middle`, is `middle`. */
function vAlignOf(sent: unknown): string | undefined {
    if (typeof sent !== "string") return undefined;
    return sent === "center" ? "middle" : sent;
}

/** What `child`, drawn where a row or a cell would be and not one, is. */
function otherDrawn(
    flatDast: HeadlessFlatDast,
    child: HeadlessFlatDastContent,
    element: Element | null,
): OtherDrawn {
    if (typeof child === "string") {
        return { kind: "text", text: collapsed(child) };
    }
    const text = collapsed(showsOfElement(flatDast, child.id));
    if (!element || isError(element)) return { kind: "error", text };
    return { kind: (element as HeadlessFlatDastElement).name, text };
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

function isNamed(element: Element | null, name: string): boolean {
    return element?.type === "element" && element.name === name;
}

/** What the `<cell>` element `element`, starting at column `col`, draws. */
function describeCell(
    flatDast: HeadlessFlatDast,
    id: number,
    element: Element,
    col: number,
): CellDescription {
    const props = propsOf(element);
    // HTML draws a `colspan` from 1 to 1000: a larger one as 1000, and
    // one below 1 as 1.
    const sentSpan = props.colSpan ?? props.colspan;
    const span =
        typeof sentSpan === "number" && sentSpan >= 1
            ? Math.min(Math.floor(sentSpan), 1000)
            : 1;
    const content = collapsed(showsOfElement(flatDast, id));
    const empty = drawnChildren(flatDast, element).length === 0;
    return {
        kind: "cell",
        text:
            empty && typeof props.text === "string"
                ? collapsed(props.text)
                : content,
        col,
        span,
        header: props.header === true,
        hAlign: props.hAlign ?? undefined,
        bottomBorder: props.bottomBorder ?? undefined,
        endBorder: props.endBorder ?? undefined,
    };
}

function describeRow(
    flatDast: HeadlessFlatDast,
    element: Element,
): RowDescription {
    const props = propsOf(element);
    const cells: (CellDescription | OtherDrawn)[] = [];
    let col = 1;
    for (const { child, element: el } of drawnChildren(flatDast, element)) {
        if (typeof child !== "string" && el && isNamed(el, "cell")) {
            const cell = describeCell(flatDast, child.id, el, col);
            cells.push(cell);
            col += cell.span;
        } else {
            cells.push(otherDrawn(flatDast, child, el));
        }
    }
    return {
        kind: "row",
        vAlign: vAlignOf(props.vAlign),
        startBorder: props.startBorder ?? undefined,
        cells,
    };
}

/** What the `<tabular>` element `element` draws. */
export function describeTabular(
    flatDast: HeadlessFlatDast,
    element: HeadlessFlatDastElement,
): TabularDescription {
    const props = propsOf(element);
    const columns: ColumnDescription[] = (
        Array.isArray(props.columnSpecs) ? props.columnSpecs : []
    ).map((spec: Record<string, unknown> | null) => ({
        width: sizeOf(spec?.width),
        topBorder:
            typeof spec?.topBorder === "string" ? spec.topBorder : "none",
    }));
    const rows: (RowDescription | OtherDrawn)[] = [];
    let numColumns = columns.length;
    for (const { child, element: el } of drawnChildren(flatDast, element)) {
        if (el && isNamed(el, "row")) {
            const row = describeRow(flatDast, el);
            rows.push(row);
            for (const cell of row.cells) {
                if (cell.kind === "cell") {
                    const c = cell as CellDescription;
                    numColumns = Math.max(numColumns, c.col + c.span - 1);
                }
            }
        } else {
            rows.push(otherDrawn(flatDast, child, el));
        }
    }
    return {
        kind: "tabular",
        width: sizeOf(props.width),
        height: sizeOf(props.height),
        topBorder: props.topBorder ?? undefined,
        numColumns,
        columns,
        rows,
    };
}

/** What the `<table>` element `element` draws: its heading, and the
 * tabular and the caption in its content. */
export function describeTable(
    flatDast: HeadlessFlatDast,
    element: HeadlessFlatDastElement,
): TableDescription {
    const props = propsOf(element);
    const tabulars: TabularDescription[] = [];
    const captions: string[] = [];
    const content: string[] = [];
    for (const { child, element: el } of drawnChildren(flatDast, element)) {
        if (el && isNamed(el, "tabular")) {
            tabulars.push(
                describeTabular(flatDast, el as HeadlessFlatDastElement),
            );
            content.push("a tabular");
        } else if (el && isNamed(el, "row")) {
            content.push("a row");
        } else {
            const drawn = otherDrawn(flatDast, child, el);
            if (drawn.kind === "caption") captions.push(drawn.text);
            content.push(entryName(drawn));
        }
    }
    const prefix =
        typeof props.titlePrefix === "string" ? props.titlePrefix : "";
    const title =
        typeof props.title === "number"
            ? collapsed(showsOfElement(flatDast, props.title))
            : null;
    return {
        kind: "table",
        heading: collapsed(prefix + (title ?? "")),
        title,
        tabular: tabulars.length === 1 ? tabulars[0] : null,
        caption: captions.length === 1 ? captions[0] : null,
        content,
    };
}

/** What `element`, a tabular or a table, draws; `null` for any other. */
export function describeTableLike(
    flatDast: HeadlessFlatDast,
    element: HeadlessFlatDastElement,
): TableLikeDescription | null {
    if (element.name === "tabular") return describeTabular(flatDast, element);
    if (element.name === "table") return describeTable(flatDast, element);
    return null;
}

/** How a value of a description is written in a message. */
function written(value: unknown): string {
    return value === undefined ? "not sent" : JSON.stringify(value);
}

/** The fields each part of a description has. */
const FIELDS_OF: Record<string, Set<string>> = {
    tabular: TABULAR_FIELDS,
    table: TABLE_FIELDS,
    row: ROW_FIELDS,
    cell: CELL_FIELDS,
    column: COLUMN_FIELDS,
};

/** The texts compared as `shows` compares them. */
const TEXT_FIELDS = new Set(["text", "heading", "title"]);

function same(field: string, want: unknown, got: unknown): boolean {
    if (
        TEXT_FIELDS.has(field) &&
        typeof want === "string" &&
        typeof got === "string"
    ) {
        return canonicalShows(want) === canonicalShows(got);
    }
    return want === got;
}

/** How an entry of a list is named in a message: `a row`, `the text ", "`. */
function entryName(entry: Record<string, unknown>): string {
    const kind = String(entry.kind ?? "column");
    if (kind === "text") return `the text ${JSON.stringify(entry.text)}`;
    if (kind === "error") return `an error box ${JSON.stringify(entry.text)}`;
    if (kind === "row" || kind === "cell" || kind === "column") {
        return entry.text !== undefined && kind === "cell"
            ? `a cell ${JSON.stringify(entry.text)}`
            : `a ${kind}`;
    }
    return `${/^[aeiou]/i.test(kind) ? "an" : "a"} ${kind} ${JSON.stringify(entry.text)}`;
}

/** How the list `got` at `path` differs from `want`: its length, then
 * each entry by the fields `want`'s names. Each entry of `want` is of
 * `kind` (a row, a cell or a column) unless it names another `kind`. */
function listDifferences(
    path: string,
    kind: string,
    want: unknown,
    got: Record<string, unknown>[],
): string[] {
    if (!Array.isArray(want)) {
        return [`${path} is a list, expected ${written(want)}`];
    }
    if (want.length !== got.length) {
        return [
            `${path}: ${got.length} drawn (${got.map(entryName).join(", ")}), expected ${want.length}`,
        ];
    }
    const differences: string[] = [];
    for (const [i, w] of want.entries()) {
        differences.push(
            ...partDifferences(
                `${path}[${i + 1}]`,
                kind,
                w as Record<string, unknown>,
                got[i],
            ),
        );
    }
    return differences;
}

/** How the part `got` (a row, a cell, a column) at `path` differs from
 * `want`, in the fields `want` names. */
function partDifferences(
    path: string,
    kind: string,
    want: Record<string, unknown>,
    got: Record<string, unknown>,
): string[] {
    const wantKind = (want.kind as string | undefined) ?? kind;
    const gotKind = (got.kind as string | undefined) ?? "column";
    if (wantKind !== gotKind) {
        return [
            `${path} is ${entryName(got)}, expected ${wantKind === kind ? `a ${kind}` : entryName({ kind: wantKind })}`,
        ];
    }
    const differences: string[] = [];
    for (const [field, value] of Object.entries(want)) {
        if (field === "kind") continue;
        if (field === "cells") {
            differences.push(
                ...listDifferences(
                    `${path}.cells`,
                    "cell",
                    value,
                    (got.cells ?? []) as Record<string, unknown>[],
                ),
            );
            continue;
        }
        if (!(field in got)) {
            differences.push(
                `${path} is ${entryName(got)}, which has no ${field}`,
            );
            continue;
        }
        if (!same(field, value, got[field])) {
            differences.push(
                `${path}.${field} is ${written(got[field])}, expected ${written(value)}`,
            );
        }
    }
    return differences;
}

/**
 * How `got`, a tabular's or a table's description, differs from `want` in
 * the fields `want` names, each as a sentence
 * (`rows[1].cells[2].hAlign is "start", expected "center"`); none when
 * every field named matches. `rows`, `cells` and `columns` are compared
 * entry by entry, each list's length too, and each entry in the fields it
 * names. A text (`text`, `heading`, `title`) is compared as `shows`
 * compares it, spaces aside.
 */
export function tableDifferences(
    want: Record<string, unknown>,
    got: TableLikeDescription,
): string[] {
    const differences: string[] = [];
    const gotFields = got as unknown as Record<string, unknown>;
    for (const [field, value] of Object.entries(want)) {
        if (field === "kind") {
            if (value !== got.kind) {
                differences.push(
                    `it is drawn as a ${got.kind}, expected ${/^[aeiou]/i.test(String(value)) ? "an" : "a"} ${value}`,
                );
            }
            continue;
        }
        if (!FIELDS_OF[got.kind].has(field)) {
            differences.push(
                `it is drawn as a ${got.kind}, which has no ${field}`,
            );
            continue;
        }
        if (
            got.kind === "table" &&
            (field === "tabular" || field === "caption")
        ) {
            differences.push(...drawnInTable(field, value, got));
            continue;
        }
        if (field === "rows" || field === "columns") {
            differences.push(
                ...listDifferences(
                    field,
                    field === "rows" ? "row" : "column",
                    value,
                    gotFields[field] as Record<string, unknown>[],
                ),
            );
            continue;
        }
        if (!same(field, value, gotFields[field])) {
            differences.push(
                `${field} is ${written(gotFields[field])}, expected ${written(value)}`,
            );
        }
    }
    return differences;
}

/** How many entries of the table `got`'s content are `entry` (`a
 * tabular`, or a caption of any text). */
function countOf(got: TableDescription, entry: string): number {
    return got.content.filter((e) =>
        entry === "a tabular" ? e === entry : e.startsWith(`${entry} `),
    ).length;
}

/** How the tabular or the caption (`field`) drawn in the table `got`
 * differs from `want`: a tabular is compared as a named tabular is, each
 * line starting `tabular.`; a caption as a text. When the table draws none,
 * or several, the line says what its content draws instead. */
function drawnInTable(
    field: "tabular" | "caption",
    want: unknown,
    got: TableDescription,
): string[] {
    const entry = field === "tabular" ? "a tabular" : "a caption";
    const plural = `${field}s`;
    const drawn = got.content.length
        ? `it draws ${got.content.join(", ")}`
        : "its content is empty";
    const count = countOf(got, entry);
    if (want === null) {
        return count === 0
            ? []
            : [
                  `${field}: ${count === 1 ? `${entry} is drawn` : `${count} ${plural} are drawn`}, expected none (${drawn})`,
              ];
    }
    if (count !== 1) {
        return [
            `${field}: ${count === 0 ? `no ${field} drawn` : `${count} ${plural} drawn`}, expected one (${drawn})`,
        ];
    }
    if (field === "caption") {
        return same("text", want, got.caption)
            ? []
            : [`caption is ${written(got.caption)}, expected ${written(want)}`];
    }
    return tableDifferences(
        want as Record<string, unknown>,
        got.tabular as TabularDescription,
    ).map((d) =>
        d.startsWith("it is drawn as") ? `tabular: ${d}` : `tabular.${d}`,
    );
}

function isMapping(value: unknown): value is Record<string, unknown> {
    return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** What is wrong with the form of the list `value` of the parts `kind`
 * (`row`, `cell`, `column`), as sentences that start at `path`. */
function listProblems(path: string, kind: string, value: unknown): string[] {
    if (!Array.isArray(value)) {
        return [`${path} is not a list of ${kind}s, each a mapping`];
    }
    const problems: string[] = [];
    for (const [i, entry] of value.entries()) {
        const at = `${path}[${i + 1}]`;
        if (!isMapping(entry)) {
            problems.push(`${at} is not a mapping`);
            continue;
        }
        for (const [field, v] of Object.entries(entry)) {
            if (!FIELDS_OF[kind].has(field)) {
                problems.push(`${at}: unknown field "${field}"`);
            } else if (field === "cells") {
                problems.push(...listProblems(`${at}.cells`, "cell", v));
            } else if (
                (field === "col" || field === "span") &&
                typeof v !== "number"
            ) {
                problems.push(`${at}.${field} is not a number`);
            } else if (field === "header" && typeof v !== "boolean") {
                problems.push(`${at}.header is not a boolean`);
            }
        }
    }
    return problems;
}

/** What is wrong with the form of the field `field` of a `renders` check
 * of a tabular or a table, as sentences; none for a field of another
 * description. */
export function tableFieldProblems(field: string, value: unknown): string[] {
    if (field === "tabular") {
        if (value === null) return [];
        if (!isMapping(value)) {
            return ["tabular is not a mapping, or null"];
        }
        const problems: string[] = [];
        for (const [f, v] of Object.entries(value)) {
            if (!TABULAR_FIELDS.has(f)) {
                problems.push(`tabular: unknown field "${f}"`);
            } else if (f === "kind" && v !== "tabular") {
                problems.push(`tabular.kind is not "tabular"`);
            } else {
                problems.push(
                    ...tableFieldProblems(f, v).map((p) => `tabular.${p}`),
                );
            }
        }
        return problems;
    }
    if (field === "caption" && value !== null && typeof value !== "string") {
        return ["caption is not a text, or null"];
    }
    if (field === "rows") return listProblems("rows", "row", value);
    if (field === "columns") return listProblems("columns", "column", value);
    if (field === "numColumns" && typeof value !== "number") {
        return ["numColumns is not a number"];
    }
    return [];
}
