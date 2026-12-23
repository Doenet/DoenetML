import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { BorderStyle, borderWidth } from "./tabular";
import { cellInlinePadding } from "../../utils/tabular-cell-padding";

type CellData = {
    props: {
        bottomBorder: BorderStyle;
        endBorder: BorderStyle;
        colspan: number;
        /** The column the cell starts in; none outside a row. */
        columnIndex?: number | null;
        hAlign: "start" | "center" | "end" | "justify";
        header: boolean;
    };
};

/**
 * Renders a `<cell>` as the JavaScript viewer does (`cell.tsx` in
 * `@doenet/doenetml`): a `<td>`, or a `<th>` in a header row, its padding,
 * alignment and borders written on it. Its side padding shrinks with the
 * width of the columns it covers (`utils/tabular-cell-padding.ts`).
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
        <Tag
            id={htmlId}
            style={style}
            colSpan={colSpan !== 1 ? colSpan : undefined}
        >
            {children}
        </Tag>
    );
};
