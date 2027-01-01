import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { sizeToCSS } from "../../utils/size-to-css";
import { tabularColumnEdgeProperties } from "../../utils/tabular-cell-padding";
import "./tabular.css";
import { asArray } from "./_view-values";
import { DrawnIn, inCells, useTableChildren } from "./_table-strays";

export type BorderStyle = "none" | "minor" | "medium" | "major";

type Size = { size: string; isAbsolute: boolean };

/**
 * A border's weight as a CSS `border-*-width`, as the JavaScript viewer
 * writes it.
 */
export function borderWidth(weight: BorderStyle) {
    if (weight === "minor") {
        return "thin";
    }
    if (weight === "medium") {
        return "medium";
    }
    return "thick";
}

export type TabularData = {
    props: {
        width?: Size;
        height?: Size;
        topBorder?: BorderStyle;
        /** How many columns the tabular has. */
        numColumns?: number;
        /** Whether it leads a list item, beside the item's number. */
        renderInlineForListItem?: boolean;
        /** One per column when the tabular has `<column>`s: each column's
         * width and top border (its alignment and end border reach the
         * cells). */
        columnSpecs?: {
            width: Size | null;
            topBorder: BorderStyle | null;
        }[];
    };
};

/**
 * Renders a `<tabular>` as the JavaScript viewer does (`tabular.tsx` in
 * `@doenet/doenetml-legacy`): a block with the usual 12px margins holding a
 * fixed-layout `<table>`, its column widths in a `<colgroup>`. The table
 * declares where each column edge falls, so that a cell can shrink its side
 * padding to the width of its columns (`utils/tabular-cell-padding.ts`).
 */
export const Tabular: BasicComponentWithPassthroughChildren<TabularData> = ({
    node,
    children,
    htmlId,
}) => {
    const props = node.data.props;
    // What it holds that is no row (text, a cell, an error box: warning
    // w0107) is drawn in a row of its own.
    const rows = useTableChildren(
        node.children,
        children,
        "row",
        (key, strays) => (
            <tr key={key}>
                <DrawnIn place="tr">{inCells(strays)}</DrawnIn>
            </tr>
        ),
    );
    const columnSpecs = asArray<NonNullable<typeof props.columnSpecs>[number]>(
        props.columnSpecs,
    );

    // The cells size their padding from the table's width, so measure it
    // before the first paint and again whenever it changes.
    const tableRef = React.useRef<HTMLTableElement>(null);
    const [measuredTableWidth, setMeasuredTableWidth] = React.useState<
        number | null
    >(null);
    React.useLayoutEffect(() => {
        const table = tableRef.current;
        if (!table) {
            return;
        }
        const measure = () =>
            setMeasuredTableWidth(table.getBoundingClientRect().width);
        measure();
        if (typeof ResizeObserver === "undefined") {
            return;
        }
        const observer = new ResizeObserver(measure);
        observer.observe(table);
        return () => observer.disconnect();
    }, []);

    const tableStyle: React.CSSProperties = {
        width: sizeToCSS(props.width),
        height: sizeToCSS(props.height),
        borderCollapse: "collapse",
        borderColor: "var(--canvasText)",
        borderRadius: "var(--mainBorderRadius)",
        tableLayout: "fixed",
        ...(tabularColumnEdgeProperties({
            columnWidths: columnSpecs.map((spec) =>
                spec.width
                    ? {
                          size: Number(spec.width.size),
                          isAbsolute: spec.width.isAbsolute,
                      }
                    : null,
            ),
            numColumns:
                Number.isSafeInteger(props.numColumns) && props.numColumns! >= 0
                    ? props.numColumns!
                    : 0,
            measuredTableWidth,
        }) as React.CSSProperties),
    };
    if (props.topBorder && props.topBorder !== "none") {
        tableStyle.borderTopStyle = "solid";
        tableStyle.borderTopWidth = borderWidth(props.topBorder);
    }

    // A column's `hAlign` and `endBorder` are not drawn on its `<col>`: the
    // core hands them down to the cells, since `text-align` doesn't pass from
    // a `<col>` to its cells, and a `<col>`'s border would beat a cell's
    // `endBorder="none"`.
    const colGroup =
        columnSpecs.length > 0 ? (
            <colgroup>
                {columnSpecs.map((spec, index) => {
                    const colStyle: React.CSSProperties = {};
                    const colWidth = sizeToCSS(spec.width ?? undefined);
                    if (colWidth !== undefined) {
                        colStyle.width = colWidth;
                    }
                    if (spec.topBorder && spec.topBorder !== "none") {
                        colStyle.borderTopStyle = "solid";
                        colStyle.borderTopWidth = borderWidth(spec.topBorder);
                    }
                    return <col key={index} style={colStyle} />;
                })}
            </colgroup>
        ) : null;

    return (
        <div
            style={{
                // No top margin when it leads a list item, so the number
                // lines up with its top.
                margin: props.renderInlineForListItem
                    ? "0 0 12px 0"
                    : "12px 0 12px 0",
            }}
        >
            <table
                id={htmlId}
                data-tabular=""
                style={tableStyle}
                ref={tableRef}
            >
                {colGroup}
                <tbody>
                    <DrawnIn place="tbody">{rows}</DrawnIn>
                </tbody>
            </table>
        </div>
    );
};
