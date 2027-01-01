/**
 * The grid of a `spreadsheet`: the current viewer's `spreadsheet.tsx`, its
 * Handsontable settings and hooks as they are there. Its own module, so
 * Handsontable is loaded only with a spreadsheet (`spreadsheet.tsx`).
 */
import React, { useRef } from "react";
import { HotTable } from "@handsontable/react-wrapper";
import type Handsontable from "handsontable/base";
import { HyperFormula } from "hyperformula";
import { registerAllModules } from "handsontable/registry";
import "handsontable/styles/handsontable.min.css";
import "handsontable/styles/ht-theme-classic.min.css";
import "./spreadsheet.css";
import { sizeToCSS } from "../../utils/size-to-css";

type Size =
    | { size: string; isAbsolute: boolean; unit?: string }
    | null
    | undefined;

/** The props the core sends a spreadsheet, as the current core's state
 * variables. */
export type SpreadsheetProps = {
    /** Every shown cell's text, row by row. */
    cells: string[][];
    columnHeaders: string[] | boolean;
    rowHeaders: string[] | boolean;
    width?: Size;
    height?: Size;
    fixedRowsTop: number;
    fixedColumnsLeft: number;
    /** From 1. */
    hiddenColumns: number[];
    /** From 1. */
    hiddenRows: number[];
    cellsFixed?: boolean[][];
    cellsInHeader?: boolean[][];
    columnWidths?: ({ size: number; isAbsolute: boolean } | null)[];
    disabled?: boolean;
    fixed?: boolean;
};

registerAllModules();

export function SpreadsheetGrid({
    darkMode,
    onChange,
    ...SVs
}: SpreadsheetProps & {
    darkMode: boolean;
    onChange: (changes: unknown, source: unknown) => void;
}) {
    // The width of the vertical scrollbar as of the last render, which the
    // percentage column widths are computed beside (see `afterRender`).
    const scrollbarWidth = useRef(0);

    const width = sizeToCSS(SVs.width ?? undefined);

    /** A cell's settings, by its physical row and column, which
     * `cellsFixed` and `cellsInHeader` are indexed by. */
    function cellSettings(row: number, col: number) {
        const cellProperties: { readOnly?: boolean; className?: string } = {};
        if (SVs.cellsFixed?.[row]?.[col]) {
            cellProperties.readOnly = true;
        }
        if (SVs.cellsInHeader?.[row]?.[col]) {
            cellProperties.className = "doenet-spreadsheet-header-cell";
        }
        return cellProperties;
    }

    /** A header cell's role, set and cleared as Handsontable reuses its
     * cells, the pinned copies included. */
    function afterRenderer(td: HTMLTableCellElement, row: number, col: number) {
        if (SVs.cellsInHeader?.[row]?.[col]) {
            td.setAttribute("role", "columnheader");
        } else {
            td.removeAttribute("role");
        }
    }

    /** The width in pixels an author gave physical column `col`, if any: a
     * percentage is of the data columns' width, less a vertical
     * scrollbar, rounded down. */
    function authoredColumnWidth(
        hot: Handsontable,
        col: number,
    ): number | undefined {
        const width = SVs.columnWidths?.[col];
        if (!width) {
            return undefined;
        }
        if (width.isAbsolute) {
            return width.size;
        }
        const viewportWidth = hot.view?.getViewportWidth();
        if (!viewportWidth) {
            return undefined;
        }
        return Math.floor(
            (width.size / 100) * (viewportWidth - scrollbarWidth.current),
        );
    }

    /** The width of the master table's vertical scrollbar, 0 if none. */
    function verticalScrollbarWidth(hot: Handsontable) {
        const holder = hot.rootElement?.querySelector<HTMLElement>(
            ".ht_master .wtHolder",
        );
        return holder
            ? Math.max(0, holder.offsetWidth - holder.clientWidth)
            : 0;
    }

    /** Keep `scrollbarWidth` in step with the table, rendering once more
     * when it changes. */
    function afterRender(this: Handsontable) {
        if (!SVs.columnWidths?.some((width) => width && !width.isAbsolute)) {
            return;
        }
        const measured = verticalScrollbarWidth(this);
        if (measured !== scrollbarWidth.current) {
            scrollbarWidth.current = measured;
            requestAnimationFrame(() => {
                if (!this.isDestroyed) {
                    this.render();
                    this.view.adjustElementsSize(true);
                }
            });
        }
    }

    /** The authored width of a visual column, else Handsontable's. */
    function applyAuthoredColumnWidth(
        this: Handsontable,
        width: number,
        visualCol: number,
    ) {
        return (
            authoredColumnWidth(this, this.toPhysicalColumn(visualCol)) ?? width
        );
    }

    return (
        <HotTable
            licenseKey="non-commercial-and-evaluation"
            // Column A is column A in every language.
            layoutDirection="ltr"
            theme={darkMode ? "ht-theme-classic-dark" : "ht-theme-classic"}
            // Handsontable's ARIA treegrid roles violate
            // aria-required-children; keep the native table semantics.
            ariaTags={false}
            data={SVs.cells.map((x) => [...x])}
            colHeaders={SVs.columnHeaders as any}
            rowHeaders={SVs.rowHeaders as any}
            // Never wider than the page: the grid scrolls in itself (#5907).
            width={width === undefined ? undefined : `min(${width}, 100%)`}
            height={sizeToCSS(SVs.height ?? undefined)}
            afterChange={(changes: any, source: any) =>
                onChange(changes, source)
            }
            formulas={{
                engine: HyperFormula,
            }}
            fixedRowsTop={SVs.fixedRowsTop}
            fixedColumnsLeft={SVs.fixedColumnsLeft}
            hiddenColumns={{
                columns: SVs.hiddenColumns.map((x) => x - 1),
                indicators: false,
            }}
            hiddenRows={{
                rows: SVs.hiddenRows.map((x) => x - 1),
                indicators: false,
            }}
            cells={cellSettings}
            modifyColWidth={applyAuthoredColumnWidth}
            beforeStretchingColumnWidth={applyAuthoredColumnWidth}
            afterRender={afterRender}
            afterRenderer={afterRenderer}
            // A fixed spreadsheet takes no edit, so the whole grid is
            // read-only, the places no `<cell>` backs included.
            readOnly={SVs.disabled || SVs.fixed}
            disableVisualSelection={SVs.disabled}
            stretchH="all"
        />
    );
}
