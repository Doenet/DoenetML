import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import {
    BasicComponent,
    BasicComponentWithPassthroughChildren,
} from "../types";
import { Tabular, type TabularData } from "./tabular";
import { useAppDispatch, useAppSelector } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import {
    darkModeSelector,
    renderingOnServerSelector,
} from "../../state/redux-slices/global";
import type { SpreadsheetProps } from "./_spreadsheet-grid";

// Handsontable and its formula engine are loaded with the first
// spreadsheet a document draws, so a document without one does not load
// them.
const SpreadsheetGrid = React.lazy(() =>
    import("./_spreadsheet-grid").then((m) => ({
        default: m.SpreadsheetGrid,
    })),
);

type SpreadsheetData = {
    props: SpreadsheetProps & {
        hidden?: boolean;
        /** Drawn as a list item's content, without its top margin. */
        renderInlineForListItem?: boolean;
    };
};

/**
 * Spreadsheet: a Handsontable grid of its cells, as the current viewer's
 * `spreadsheet`, with its headers, its fixed and hidden rows and columns,
 * its read-only and header cells, its column widths and HyperFormula's
 * formulas. Each edit is the core's `onChange`, with Handsontable's
 * changes. Not drawn on a server.
 *
 * The cells core sends a spreadsheet as a `tabular` with its grid of cells
 * (#2923); `TabularOrSpreadsheet` brings that one here.
 */
export const Spreadsheet: BasicComponent<SpreadsheetData> = ({
    node,
    htmlId,
}) => {
    const dispatch = useAppDispatch();
    const onServer = useAppSelector(renderingOnServerSelector);
    const darkMode = useAppSelector(darkModeSelector);
    const { hidden, renderInlineForListItem, ...props } = node.data.props;
    const id = node.data.id;
    const onChange = React.useCallback(
        (changes: unknown, source: unknown) => {
            const action: Action = {
                component: "spreadsheet",
                componentIdx: id,
                actionName: "onChange",
                args: { changes, source } as Record<string, unknown>,
            };
            dispatch(coreActions.dispatchAction(action));
        },
        [dispatch, id],
    );
    if (hidden) return null;
    return (
        <div
            id={htmlId}
            style={{
                margin: renderInlineForListItem
                    ? "0 0 12px 0"
                    : "12px 0 12px 0",
            }}
        >
            {onServer ? null : (
                <React.Suspense fallback={null}>
                    <SpreadsheetGrid
                        {...props}
                        darkMode={darkMode}
                        onChange={onChange}
                    />
                </React.Suspense>
            )}
        </div>
    );
};

/**
 * A `tabular`, or the spreadsheet the cells core sends as one: a
 * spreadsheet is the `tabular` that carries its grid of `cells`, which it
 * draws as the current viewer's Handsontable grid, not as a table of its
 * rows (whose cells would show their formulas as written).
 */
export const TabularOrSpreadsheet: BasicComponentWithPassthroughChildren<
    TabularData | SpreadsheetData
> = (props) =>
    "cells" in (props.node.data.props ?? {}) ? (
        <Spreadsheet {...(props as Parameters<typeof Spreadsheet>[0])} />
    ) : (
        <Tabular {...(props as Parameters<typeof Tabular>[0])} />
    );
