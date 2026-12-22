import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { BorderStyle, borderWidth } from "./tabular";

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
 * written on it.
 */
export const Row: BasicComponentWithPassthroughChildren<RowData> = ({
    node,
    children,
    htmlId,
}) => {
    const { startBorder, vAlign } = node.data.props;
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
            {children}
        </tr>
    );
};
