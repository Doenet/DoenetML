/**
 * The layout of a `<sideBySide>`, an `<sbsGroup>`, a `<tabular>` and a
 * division's box, resolved from their literal attributes (ADR 0089). They
 * are presentation, not state: the core accepts them as written and keeps
 * no cell for them, and this module resolves them the way the current
 * core's state variables do (`SideBySide.js`, `Tabular.js`, `Row.js`,
 * `Cell.js`, `Col.js`), so the parity adapter reads the same values the
 * current core's tests read. The bridge sends the attributes as written;
 * the prototype resolves them for itself (its `_layout.ts`).
 */
import { CellsTable } from "./table";
import { childComponents, parentOfType } from "./contracts";

/** A size as written: a number and whether its unit is absolute. */
export type Size = { size: number; isAbsolute: boolean };

/** Each unit's size in pixels, or in percent for `%` and `em`, as the
 * current core's `componentSize` converts it. */
const UNITS: Record<string, number> = {
    "": 1,
    px: 1,
    pixel: 1,
    pixels: 1,
    "%": 1,
    em: 100,
    in: 96,
    inch: 96,
    inches: 96,
    pt: 1.333333333333,
    mm: 3.7795296,
    millimeter: 3.7795296,
    millimeters: 3.7795296,
    cm: 37.795296,
    centimeter: 37.795296,
    centimeters: 37.795296,
};

/** A size as written (`40%`, `2em`, `100px`, `100`), or null when it is
 * none. Any unit but `%` and `em` is absolute. */
export function parseSize(text: string): Size | null {
    const m = /^(-?[\d.]+)\s*(.*)$/.exec(text.trim());
    if (!m) return null;
    const value = Number(m[1]);
    if (!Number.isFinite(value)) return null;
    const unit = m[2].trim();
    return {
        size: (UNITS[unit] ?? 1) * value,
        isAbsolute: !(unit === "%" || unit === "em"),
    };
}

/** The sizes a list attribute writes, one per word. */
function sizeList(text: string): (Size | null)[] {
    return text.trim().split(/\s+/).filter(Boolean).map(parseSize);
}

/** A size's number, or null for none or a non-finite one. Absolute sizes
 * are read as relative, as the current core reads them (with the warning
 * the core's lint gives). */
function sizeNumber(size: Size | null | undefined): number | null {
    return size && Number.isFinite(size.size) ? size.size : null;
}

const VALIGNS = ["top", "middle", "bottom"];

/** What a side-by-side or an sbsGroup resolves to, as the current core's
 * state variables of the same names. Widths and margins are percents of
 * the row. */
export type PanelLayout = {
    /** How many panels: a side-by-side's children, an sbsGroup's most. */
    numPanels: number;
    /** The widths given, by the element or its group (`allWidthsSpecified`,
     * an sbsGroup's `specifiedWidths`). */
    specifiedWidths: (number | null)[];
    /** The two margins given (`allMarginsSpecified`, `specifiedMargins`). */
    specifiedMargins: (number | null)[];
    widths: number[];
    margins: number[];
    /** The space between two panels, beside their margins. */
    gapWidth: number;
    valigns: string[];
};

/** The panels' widths, margins and gap, from those given: what is left of
 * 100% goes to the widths not given, else to the margins not given, else
 * between the panels; more than 100% is scaled to fit. */
function fitPanels(
    numPanels: number,
    specifiedWidths: (number | null)[],
    specifiedMargins: (number | null)[],
): { widths: number[]; margins: number[]; gapWidth: number } {
    const widths: (number | null)[] = specifiedWidths.slice(0, numPanels);
    while (widths.length < numPanels) widths.push(null);
    const margins: (number | null)[] = [
        specifiedMargins[0] ?? null,
        specifiedMargins[1] ?? null,
    ];
    let gapWidth = 0;
    let totalWidth = 0;
    let widthsUndefined = 0;
    for (const w of widths) {
        if (w === null) widthsUndefined++;
        else totalWidth += w;
    }
    let totalMargin = 0;
    let marginsUndefined = 0;
    for (const m of margins) {
        if (m === null) marginsUndefined++;
        else totalMargin += m;
    }
    totalMargin *= numPanels;
    const total = totalWidth + totalMargin;
    if (total >= 100) {
        const scale = 100 / total;
        for (let i = 0; i < numPanels; i++) {
            widths[i] = widths[i] === null ? 0 : widths[i]! * scale;
        }
        for (let i = 0; i < 2; i++) {
            margins[i] = margins[i] === null ? 0 : margins[i]! * scale;
        }
    } else if (widthsUndefined > 0) {
        const each = (100 - total) / widthsUndefined;
        for (let i = 0; i < numPanels; i++) {
            if (widths[i] === null) widths[i] = each;
        }
        for (let i = 0; i < 2; i++) {
            if (margins[i] === null) margins[i] = 0;
        }
    } else if (marginsUndefined > 0) {
        const each = (100 - total) / (marginsUndefined * numPanels);
        for (let i = 0; i < 2; i++) {
            if (margins[i] === null) margins[i] = each;
        }
    } else if (numPanels > 1) {
        gapWidth = (100 - total) / (numPanels - 1);
    } else if (numPanels === 1) {
        margins[1] = 100 - (margins[0]! + widths[0]!);
    }
    return {
        widths: widths.map((w) => w ?? 0),
        margins: margins.map((m) => m ?? 0),
        gapWidth,
    };
}

/** The widths an element writes for `n` panels: `widths`, one each, the
 * rest not given; else `width`, the same for each; else none. Through the
 * element an `extend` copies. */
function writtenWidths(
    table: CellsTable,
    c: number,
    n: number,
): (number | null | undefined)[] {
    const widths = table.attrThrough(c, "widths");
    if (widths !== null) {
        const sizes = sizeList(widths);
        return Array.from({ length: n }, (_, i) =>
            i < sizes.length ? sizeNumber(sizes[i]) : undefined,
        );
    }
    const width = table.attrThrough(c, "width");
    if (width !== null) {
        const size = sizeNumber(parseSize(width));
        return Array.from({ length: n }, () => size);
    }
    return Array.from({ length: n }, () => undefined);
}

/** The two margins an element writes: one for both sides, or the first
 * two; `undefined` when it writes no `margins`. */
function writtenMargins(
    table: CellsTable,
    c: number,
): (number | null)[] | undefined {
    const margins = table.attrThrough(c, "margins");
    if (margins === null) return undefined;
    const sizes = sizeList(margins);
    if (sizes.length === 0) return [null, null];
    if (sizes.length === 1) {
        const m = sizeNumber(sizes[0]);
        return [m, m];
    }
    return [sizeNumber(sizes[0]), sizeNumber(sizes[1])];
}

/** The alignments an element writes for `n` panels, as `writtenWidths`;
 * a value that is no alignment is `top`. */
function writtenValigns(
    table: CellsTable,
    c: number,
    n: number,
): (string | undefined)[] {
    const valid = (v: string) => {
        const l = v.trim().toLowerCase();
        return VALIGNS.includes(l) ? l : "top";
    };
    const valigns = table.attrThrough(c, "valigns");
    if (valigns !== null) {
        const words = valigns.trim().split(/\s+/).filter(Boolean);
        return Array.from({ length: n }, (_, i) =>
            i < words.length ? valid(words[i]) : undefined,
        );
    }
    const valign = table.attrThrough(c, "valign");
    if (valign !== null) {
        return Array.from({ length: n }, () => valid(valign));
    }
    return Array.from({ length: n }, () => undefined);
}

/** An `<sbsGroup>`'s layout: for as many panels as its widest
 * side-by-side has. */
export function sbsGroupLayout(table: CellsTable, g: number): PanelLayout {
    const numPanels = Math.max(
        0,
        ...childComponents(table, g)
            .filter((k) => table.componentType(k) === "sideBySide")
            .map((k) => numPanelsOf(table, k)),
    );
    const specifiedWidths = writtenWidths(table, g, numPanels).map(
        (w) => w ?? null,
    );
    const specifiedMargins = writtenMargins(table, g) ?? [null, null];
    const valigns = writtenValigns(table, g, numPanels).map((v) => v ?? "top");
    return {
        numPanels,
        specifiedWidths,
        specifiedMargins,
        ...fitPanels(numPanels, specifiedWidths, specifiedMargins),
        valigns,
    };
}

/** How many panels a side-by-side has: its children. */
function numPanelsOf(table: CellsTable, c: number): number {
    return childComponents(table, c).length;
}

/** A `<sideBySide>`'s layout: what it writes, else what the `<sbsGroup>`
 * it sits in gives. */
export function sideBySideLayout(table: CellsTable, c: number): PanelLayout {
    const numPanels = numPanelsOf(table, c);
    const g = parentOfType(table, c, "sbsGroup");
    const group = g === null ? null : sbsGroupLayout(table, g);
    const specifiedWidths = writtenWidths(table, c, numPanels).map((w, i) =>
        w !== undefined ? w : (group?.specifiedWidths[i] ?? null),
    );
    const specifiedMargins = writtenMargins(table, c) ??
        group?.specifiedMargins ?? [null, null];
    const valigns = writtenValigns(table, c, numPanels).map(
        (v, i) => v ?? group?.valigns[i] ?? "top",
    );
    return {
        numPanels,
        specifiedWidths,
        specifiedMargins,
        ...fitPanels(numPanels, specifiedWidths, specifiedMargins),
        valigns,
    };
}

// ---- tabular ---------------------------------------------------------------

const HALIGNS = ["start", "center", "end", "justify"];
const BORDERS = ["none", "minor", "medium", "major"];

/** The largest `colSpan` a cell has, as HTML clamps `colspan`. */
export const MAX_COLSPAN = 1000;

/** An attribute read against a vocabulary, any case: the value, or
 * `fallback` when it is not one of the vocabulary's. */
function vocabulary(
    text: string,
    values: string[],
    fallback: string | null,
): string | null {
    const l = text.trim().toLowerCase();
    return values.includes(l) ? l : fallback;
}

/** A tabular's setting, as written and valid, or null. */
function tabularSetting(
    table: CellsTable,
    t: number | null,
    name: string,
    values: string[],
): string | null {
    if (t === null) return null;
    const text = table.attrThrough(t, name);
    return text === null ? null : vocabulary(text, values, null);
}

/** A row's or a cell's setting as written: its value, or `fallback` when
 * it is no value of the vocabulary; null when not written. */
function ownSetting(
    table: CellsTable,
    c: number | null,
    name: string,
    values: string[],
    fallback: string,
): string | null {
    if (c === null) return null;
    const text = table.attrThrough(c, name);
    return text === null ? null : vocabulary(text, values, fallback);
}

/** One `<col>`'s settings: each null when not written (or no value). */
export type ColumnSpec = {
    width: Size | null;
    halign: string | null;
    topBorder: string | null;
    endBorder: string | null;
};

/** A `<col>`'s settings. */
export function colLayout(table: CellsTable, col: number): ColumnSpec {
    const width = table.attrThrough(col, "width");
    const setting = (name: string, values: string[]) => {
        const text = table.attrThrough(col, name);
        return text === null ? null : vocabulary(text, values, null);
    };
    return {
        width: width === null ? null : parseSize(width),
        halign: setting("halign", HALIGNS),
        topBorder: setting("topBorder", BORDERS),
        endBorder: setting("endBorder", BORDERS),
    };
}

/** The settings of each `<column>` of tabular `t`, in order. */
export function columnAttributes(table: CellsTable, t: number): ColumnSpec[] {
    return childComponents(table, t)
        .filter((k) => table.componentType(k) === "column")
        .map((k) => colLayout(table, k));
}

/** How many columns a cell covers: a whole number from 1 to
 * `MAX_COLSPAN`. */
function colSpanOf(table: CellsTable, cell: number): number {
    const text = table.attrThrough(cell, "colSpan");
    const n = text === null ? 1 : Number(text.trim());
    return Number.isInteger(n) && n > 0 ? Math.min(n, MAX_COLSPAN) : 1;
}

/** The cells of a row, in order. */
function cellsOf(table: CellsTable, row: number): number[] {
    return childComponents(table, row).filter(
        (k) => table.componentType(k) === "cell",
    );
}

/** The column each cell of a row starts in, and how many columns the
 * row reaches. */
export function rowColumns(
    table: CellsTable,
    row: number,
): { starts: number[]; numColumns: number } {
    const starts: number[] = [];
    let next = 0;
    for (const cell of cellsOf(table, row)) {
        starts.push(next);
        next += colSpanOf(table, cell);
    }
    return { starts, numColumns: next };
}

/** A tabular's columns: its `<col>`s, or the furthest a row reaches,
 * whichever is more. */
export function numColumns(table: CellsTable, t: number): number {
    let n = columnAttributes(table, t).length;
    for (const k of childComponents(table, t)) {
        if (table.componentType(k) === "row") {
            n = Math.max(n, rowColumns(table, k).numColumns);
        }
    }
    return n;
}

/** A tabular's column settings, one per column; none without a `<col>`. */
export function columnSpecs(table: CellsTable, t: number): ColumnSpec[] {
    const cols = columnAttributes(table, t);
    if (cols.length === 0) return [];
    const n = numColumns(table, t);
    return Array.from(
        { length: n },
        (_, i) =>
            cols[i] ?? {
                width: null,
                halign: null,
                topBorder: null,
                endBorder: null,
            },
    );
}

/** What a tabular draws itself: its size and top border. */
export function tabularLayout(table: CellsTable, t: number) {
    const width = table.attrThrough(t, "width");
    const height = table.attrThrough(t, "height");
    return {
        width: (width === null ? null : parseSize(width)) ?? {
            size: 100,
            isAbsolute: false,
        },
        height: height === null ? null : parseSize(height),
        halign: tabularSetting(table, t, "halign", HALIGNS) ?? "start",
        valign: tabularSetting(table, t, "valign", VALIGNS) ?? "middle",
        topBorder: tabularSetting(table, t, "topBorder", BORDERS) ?? "none",
        startBorder: tabularSetting(table, t, "startBorder", BORDERS) ?? "none",
        bottomBorder:
            tabularSetting(table, t, "bottomBorder", BORDERS) ?? "none",
        endBorder: tabularSetting(table, t, "endBorder", BORDERS) ?? "none",
        numColumns: numColumns(table, t),
        columnSpecs: columnSpecs(table, t),
    };
}

/** A row's settings: its own, else its tabular's, else the default. */
export function rowLayout(table: CellsTable, row: number) {
    const t = parentOfType(table, row, "tabular");
    const setting = (
        name: string,
        values: string[],
        fallback: string,
    ): string =>
        ownSetting(table, row, name, values, fallback) ??
        tabularSetting(table, t, name, values) ??
        fallback;
    const header = table.attrThrough(row, "header");
    return {
        halign: setting("halign", HALIGNS, "start"),
        valign: setting("valign", VALIGNS, "middle"),
        startBorder: setting("startBorder", BORDERS, "none"),
        bottomBorder: setting("bottomBorder", BORDERS, "none"),
        header: header !== null && header.trim().toLowerCase() !== "false",
    };
}

/** A cell's settings, in PreTeXt's order: alignment from the cell, its
 * row, its column and the tabular; its bottom border from the cell, its
 * row and the tabular; its end border from the cell, the last column it
 * covers and the tabular. */
export function cellLayout(table: CellsTable, cell: number) {
    const row = parentOfType(table, cell, "row");
    const t = row === null ? null : parentOfType(table, row, "tabular");
    const cols = t === null ? [] : columnAttributes(table, t);
    const colSpan = colSpanOf(table, cell);
    let columnIndex: number | null = null;
    if (row !== null) {
        const position = cellsOf(table, row).indexOf(cell);
        columnIndex = rowColumns(table, row).starts[position] ?? null;
    }
    const column = (i: number | null) => (i === null ? undefined : cols[i]);
    const halign =
        ownSetting(table, cell, "halign", HALIGNS, "start") ??
        ownSetting(table, row, "halign", HALIGNS, "start") ??
        column(columnIndex)?.halign ??
        tabularSetting(table, t, "halign", HALIGNS) ??
        "start";
    const bottomBorder =
        ownSetting(table, cell, "bottomBorder", BORDERS, "none") ??
        ownSetting(table, row, "bottomBorder", BORDERS, "none") ??
        tabularSetting(table, t, "bottomBorder", BORDERS) ??
        "none";
    const last = columnIndex === null ? null : columnIndex + colSpan - 1;
    const endBorder =
        ownSetting(table, cell, "endBorder", BORDERS, "none") ??
        column(last)?.endBorder ??
        tabularSetting(table, t, "endBorder", BORDERS) ??
        "none";
    return {
        columnIndex,
        colSpan,
        halign,
        bottomBorder,
        endBorder,
        inHeader: row !== null && rowLayout(table, row).header,
    };
}

/** Divisions drawn boxed unless `boxed="false"`, as in the current core. */
const BOXED_BY_DEFAULT = new Set(["objectives"]);

/** Whether a division of tag `tag` is drawn boxed: its own `boxed`, else
 * a cascade's `boxAll` when it is one of the cascade's steps (ADR 0062),
 * else its tag's default, as in the current core. */
export function sectionBoxed(table: CellsTable, c: number, tag: string) {
    const on = (k: number, name: string) => {
        const text = table.attr(k, name);
        return text !== null && text.trim().toLowerCase() !== "false";
    };
    if (table.attr(c, "boxed") !== null) return on(c, "boxed");
    const p = parentOfType(table, c, "cascade");
    if (p !== null && on(p, "boxAll")) return true;
    return BOXED_BY_DEFAULT.has(tag);
}
