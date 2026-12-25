import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { BorderStyle, borderWidth } from "./tabular";
import { inCells, useTableChildren } from "./_table-strays";

type RowData = {
    props: {
        startBorder: BorderStyle;
        vAlign: "top" | "center" | "bottom";
    };
};

/** The CSS `vertical-align` for each of a row's `vAlign`s. */
const VERTICAL_ALIGN: Record<string, string> = {
    top: "top",
    center: "middle",
    bottom: "bottom",
};

/**
 * Renders a `<row>` as the JavaScript viewer does (`row.tsx` in
 * `@doenet/doenetml`): a `<tr>` with its vertical alignment and start border
 * written on it. What it holds that is no cell (text, a value, an error
 * box: warning w0107) is drawn in a cell of its own (`useTableChildren`).
 */
export const Row: BasicComponentWithPassthroughChildren<RowData> = ({
    node,
    children,
    htmlId,
}) => {
    const { startBorder, vAlign } = node.data.props;
    const cells = useTableChildren(
        node.children,
        children,
        "cell",
        (key, strays) => (
            <React.Fragment key={key}>{inCells(strays)}</React.Fragment>
        ),
    );
    const style: React.CSSProperties = {};
    if (vAlign) {
        style.verticalAlign = VERTICAL_ALIGN[vAlign] ?? "middle";
    }
    if (startBorder && startBorder !== "none") {
        style.borderInlineStartStyle = "solid";
        style.borderInlineStartWidth = borderWidth(startBorder);
    }
    return (
        <tr id={htmlId} style={style}>
            {cells}
        </tr>
    );
};
