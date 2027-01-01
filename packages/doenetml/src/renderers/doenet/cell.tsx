import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { BorderStyle, borderWidth } from "./tabular";
import { cellInlinePadding } from "../../utils/tabular-cell-padding";
import { DrawnIn, InTable } from "./_table-strays";

type CellData = {
    props: {
        bottomBorder: BorderStyle;
        endBorder: BorderStyle;
        colspan: number;
        /** The column the cell starts in; none outside a row. */
        columnIndex?: number | null;
        hAlign: "start" | "center" | "end" | "justify";
        header: boolean;
        /** What the cell holds as text: its `prefill` when it holds
         * nothing (tabular.cell-prefill). */
        text?: string;
    };
};

/** Whether the cell holds nothing but white space. */
function holdsNothing(children: readonly unknown[]): boolean {
    return children.every((c) => typeof c === "string" && c.trim() === "");
}

/**
 * Renders a `<cell>` as the JavaScript viewer does (`cell.tsx` in
 * `@doenet/doenetml-legacy`): a `<td>`, or a `<th>` in a header row, its padding,
 * alignment and borders written on it. Its side padding shrinks with the
 * width of the columns it covers (`utils/tabular-cell-padding.ts`). A
 * cell that holds nothing, or only white space, draws its `prefill`, which
 * the core gives as its `text` (tabular.cell-prefill; DoenetViewer draws
 * `SVs.text` for a cell with no children). A cell drawn where no row
 * holds it is drawn in a table of its own (`InTable`).
 */
export const Cell: BasicComponentWithPassthroughChildren<CellData> = ({
    node,
    children,
    htmlId,
}) => {
    const { bottomBorder, endBorder, colspan, columnIndex, hAlign, header } =
        node.data.props;
    const colSpan = colspan ?? 1;
    const style: React.CSSProperties = {
        paddingBlock: "3px",
        paddingInline: cellInlinePadding({ columnIndex, colSpan }),
    };
    if (hAlign) {
        style.textAlign = hAlign;
    }
    if (bottomBorder && bottomBorder !== "none") {
        style.borderBottomStyle = "solid";
        style.borderBottomWidth = borderWidth(bottomBorder);
    }
    if (endBorder && endBorder !== "none") {
        style.borderInlineEndStyle = "solid";
        style.borderInlineEndWidth = borderWidth(endBorder);
    }
    const Tag = header ? "th" : "td";
    return (
        <InTable needs="tr">
            <Tag
                id={htmlId}
                style={style}
                colSpan={colSpan !== 1 ? colSpan : undefined}
            >
                <DrawnIn place={null}>
                    {holdsNothing(node.children)
                        ? (node.data.props.text ?? "")
                        : children}
                </DrawnIn>
            </Tag>
        </InTable>
    );
};
