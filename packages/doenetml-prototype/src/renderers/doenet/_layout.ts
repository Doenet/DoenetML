/**
 * The layout of a `<sideBySide>`, an `<sbsGroup>`, a `<tabular>` and a
 * division's box, resolved from the attributes as written (ADR 0089), as the
 * current core's state variables resolve them (`SideBySide.js`, `Tabular.js`,
 * `Row.js`, `Cell.js`, `Col.js`). The core sends the attributes as written
 * and leaves resolving them to the viewer (ADR 0120, step 5): what needs
 * only the attributes, not the document's state, is the viewer's.
 *
 * Pure functions of the props the renderers get: every attribute is its
 * text as written, or null when it is not written.
 */

/** An attribute as written, or null when it is not. */
export type Written = string | null | undefined;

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
export function parseSize(text: Written): Size | null {
    if (text == null) return null;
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
 * are read as relative, as the current core reads them. */
function sizeNumber(size: Size | null | undefined): number | null {
    return size && Number.isFinite(size.size) ? size.size : null;
}

/** Whether an on/off attribute is on: written, and not `false`. */
export function flag(text: Written): boolean {
    return text != null && text.trim().toLowerCase() !== "false";
}

const VALIGNS = ["top", "middle", "bottom"];

// ---- side-by-side ----------------------------------------------------------

/** What a side-by-side or an sbsGroup writes of its panels. */
export type PanelAttributes = {
    widths?: Written;
    width?: Written;
    margins?: Written;
    valigns?: Written;
    valign?: Written;
};

/** What a side-by-side resolves to. Widths and margins are percents of the
 * row. */
export type PanelLayout = {
    widths: number[];
    margins: number[];
    /** The space between two panels, beside their margins. */
    gapWidth: number;
    valigns: string[];
};

/** The panels' widths, margins and gap, from those given: what is left of
 * 100% goes to the widths not given, else to the margins not given, else
 * between the panels; more than 100% is scaled to fit. */
export function fitPanels(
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

/** The widths written for `n` panels: `widths`, one each, the rest not
 * given (`undefined`); else `width`, the same for each; else none. */
function writtenWidths(
    a: PanelAttributes,
    n: number,
): (number | null | undefined)[] {
    if (a.widths != null) {
        const sizes = sizeList(a.widths);
        return Array.from({ length: n }, (_, i) =>
            i < sizes.length ? sizeNumber(sizes[i]) : undefined,
        );
    }
    if (a.width != null) {
        const size = sizeNumber(parseSize(a.width));
        return Array.from({ length: n }, () => size);
    }
    return Array.from({ length: n }, () => undefined);
}

/** The two margins written: one for both sides, or the first two;
 * `undefined` when no `margins` is written. */
function writtenMargins(a: PanelAttributes): (number | null)[] | undefined {
    if (a.margins == null) return undefined;
    const sizes = sizeList(a.margins);
    if (sizes.length === 0) return [null, null];
    if (sizes.length === 1) {
        const m = sizeNumber(sizes[0]);
        return [m, m];
    }
    return [sizeNumber(sizes[0]), sizeNumber(sizes[1])];
}

/** The alignments written for `n` panels, as `writtenWidths`; a value
 * that is no alignment is `top`. */
function writtenValigns(a: PanelAttributes, n: number): (string | undefined)[] {
    const valid = (v: string) => {
        const l = v.trim().toLowerCase();
        return VALIGNS.includes(l) ? l : "top";
    };
    if (a.valigns != null) {
        const words = a.valigns.trim().split(/\s+/).filter(Boolean);
        return Array.from({ length: n }, (_, i) =>
            i < words.length ? valid(words[i]) : undefined,
        );
    }
    if (a.valign != null) {
        const v = valid(a.valign);
        return Array.from({ length: n }, () => v);
    }
    return Array.from({ length: n }, () => undefined);
}

/** A side-by-side's layout for `numPanels` panels: what it writes, else
 * what the `<sbsGroup>` it sits in writes (`group`, for as many panels as
 * the group's widest side-by-side has, `groupPanels`). */
export function sideBySideLayout(
    own: PanelAttributes,
    numPanels: number,
    group?: PanelAttributes | null,
    groupPanels: number = numPanels,
): PanelLayout {
    const groupWidths = group
        ? writtenWidths(group, groupPanels).map((w) => w ?? null)
        : [];
    const groupValigns = group
        ? writtenValigns(group, groupPanels).map((v) => v ?? "top")
        : [];
    const specifiedWidths = writtenWidths(own, numPanels).map((w, i) =>
        w !== undefined ? w : (groupWidths[i] ?? null),
    );
    const specifiedMargins = writtenMargins(own) ??
        (group ? writtenMargins(group) : undefined) ?? [null, null];
    const valigns = writtenValigns(own, numPanels).map(
        (v, i) => v ?? groupValigns[i] ?? "top",
    );
    return {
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
 * `fallback` when it is not one of the vocabulary's; null when not
 * written. */
function vocabulary(
    text: Written,
    values: string[],
    fallback: string | null,
): string | null {
    if (text == null) return null;
    const l = text.trim().toLowerCase();
    return values.includes(l) ? l : fallback;
}

/** What a tabular writes. */
export type TabularAttributes = {
    width?: Written;
    height?: Written;
    halign?: Written;
    valign?: Written;
    topBorder?: Written;
    startBorder?: Written;
    bottomBorder?: Written;
    endBorder?: Written;
};

/** What a `<column>` writes. */
export type ColumnAttributes = {
    width?: Written;
    halign?: Written;
    topBorder?: Written;
    endBorder?: Written;
};

/** What a row writes. */
export type RowAttributes = {
    halign?: Written;
    valign?: Written;
    startBorder?: Written;
    bottomBorder?: Written;
    header?: Written;
};

/** What a cell writes. */
export type CellAttributes = {
    halign?: Written;
    bottomBorder?: Written;
    endBorder?: Written;
    colSpan?: Written | number;
};

/** One `<column>`'s settings: each null when not written (or no value). */
export type ColumnSpec = {
    width: Size | null;
    halign: string | null;
    topBorder: string | null;
    endBorder: string | null;
};

export function columnSpec(c: ColumnAttributes): ColumnSpec {
    return {
        width: parseSize(c.width),
        halign: vocabulary(c.halign, HALIGNS, null),
        topBorder: vocabulary(c.topBorder, BORDERS, null),
        endBorder: vocabulary(c.endBorder, BORDERS, null),
    };
}

/** How many columns a cell covers: a whole number from 1 to
 * `MAX_COLSPAN`. */
export function colSpanOf(cell: CellAttributes): number {
    // A number from the JavaScript core, which resolves it itself.
    const n = cell.colSpan == null ? 1 : Number(String(cell.colSpan).trim());
    return Number.isInteger(n) && n > 0 ? Math.min(n, MAX_COLSPAN) : 1;
}

/** The column each cell of a row starts in, and how many columns the row
 * reaches. */
export function rowColumns(cells: CellAttributes[]): {
    starts: number[];
    numColumns: number;
} {
    const starts: number[] = [];
    let next = 0;
    for (const cell of cells) {
        starts.push(next);
        next += colSpanOf(cell);
    }
    return { starts, numColumns: next };
}

/** A tabular's columns: its `<column>`s, or the furthest a row reaches,
 * whichever is more. */
export function numColumns(
    columns: ColumnAttributes[],
    rows: CellAttributes[][],
): number {
    let n = columns.length;
    for (const cells of rows) n = Math.max(n, rowColumns(cells).numColumns);
    return n;
}

/** What a tabular draws itself: its size and top border, and one spec per
 * column (none without a `<column>`). */
export function tabularLayout(
    t: TabularAttributes,
    columns: ColumnAttributes[],
    rows: CellAttributes[][],
) {
    const n = numColumns(columns, rows);
    const specs = columns.map(columnSpec);
    return {
        width: parseSize(t.width) ?? { size: 100, isAbsolute: false },
        height: parseSize(t.height),
        topBorder: vocabulary(t.topBorder, BORDERS, null) ?? "none",
        numColumns: n,
        columnSpecs:
            specs.length === 0
                ? []
                : Array.from(
                      { length: n },
                      (_, i) =>
                          specs[i] ?? {
                              width: null,
                              halign: null,
                              topBorder: null,
                              endBorder: null,
                          },
                  ),
    };
}

/** A row's start border, alignment and whether it is a header: its own,
 * else its tabular's, else the default. */
export function rowLayout(row: RowAttributes, t: TabularAttributes) {
    const setting = (
        own: Written,
        tab: Written,
        values: string[],
        fallback: string,
    ): string =>
        vocabulary(own, values, fallback) ??
        vocabulary(tab, values, null) ??
        fallback;
    return {
        halign: setting(row.halign, t.halign, HALIGNS, "start"),
        valign: setting(row.valign, t.valign, VALIGNS, "middle"),
        startBorder: setting(row.startBorder, t.startBorder, BORDERS, "none"),
        bottomBorder: setting(
            row.bottomBorder,
            t.bottomBorder,
            BORDERS,
            "none",
        ),
        header: flag(row.header),
    };
}

/** A cell's settings, in PreTeXt's order: alignment from the cell, its
 * row, its column and the tabular; its bottom border from the cell, its
 * row and the tabular; its end border from the cell, the last column it
 * covers and the tabular. `columnIndex` is the column it starts in, from
 * `rowColumns`. */
export function cellLayout(
    cell: CellAttributes,
    row: RowAttributes,
    t: TabularAttributes,
    columns: ColumnAttributes[],
    columnIndex: number | null,
) {
    const cols = columns.map(columnSpec);
    const colSpan = colSpanOf(cell);
    const column = (i: number | null) => (i === null ? undefined : cols[i]);
    const halign =
        vocabulary(cell.halign, HALIGNS, "start") ??
        vocabulary(row.halign, HALIGNS, "start") ??
        column(columnIndex)?.halign ??
        vocabulary(t.halign, HALIGNS, null) ??
        "start";
    const bottomBorder =
        vocabulary(cell.bottomBorder, BORDERS, "none") ??
        vocabulary(row.bottomBorder, BORDERS, "none") ??
        vocabulary(t.bottomBorder, BORDERS, null) ??
        "none";
    const last = columnIndex === null ? null : columnIndex + colSpan - 1;
    const endBorder =
        vocabulary(cell.endBorder, BORDERS, "none") ??
        column(last)?.endBorder ??
        vocabulary(t.endBorder, BORDERS, null) ??
        "none";
    return {
        columnIndex,
        colSpan,
        halign,
        bottomBorder,
        endBorder,
        inHeader: flag(row.header),
    };
}

// ---- divisions ---------------------------------------------------------------

/** Divisions drawn boxed unless `boxed="false"`, as in the current core. */
const BOXED_BY_DEFAULT = new Set(["objectives"]);

/** Whether a division is drawn boxed: an aside always; a proof by its
 * `boxed`; any other by its own `boxed`, else a cascade's `boxAll` when it
 * is one of the cascade's steps (ADR 0062), else its type's default. */
export function divisionBoxed(
    divisionType: string,
    boxed: Written,
    cascadeBoxAll: Written,
): boolean {
    if (divisionType === "aside") return true;
    if (divisionType === "proof") return flag(boxed);
    if (boxed != null) return flag(boxed);
    if (flag(cascadeBoxAll)) return true;
    return BOXED_BY_DEFAULT.has(divisionType);
}
