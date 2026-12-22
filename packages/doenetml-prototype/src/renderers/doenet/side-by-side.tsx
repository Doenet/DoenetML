import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import "./side-by-side.css";

type SideBySideData = {
    props: {
        /** Widths in percent of the row; NaN shares what is left. */
        widths: number[];
        /** The margins on each panel's leading and trailing side, in
         * percent of the row. */
        margins?: number[];
        /** The space between two panels, beside their margins, in percent
         * of the row. */
        gapWidth?: number;
        /** Each panel's vertical alignment: `top`, `middle` or `bottom`. */
        valigns?: string[];
    };
};

const ALIGN_SELF: Record<string, string> = {
    top: "flex-start",
    middle: "center",
    bottom: "flex-end",
};

/**
 * SideBySide renders its children in a row, each its width, between its
 * margins, aligned as its `valigns` say.
 *
 * Sample code
 * -----------
 * ```
   <sideBySide widths="40% 50%" margins="2% 3%" valigns="top bottom"><p>left</p><p>right</p></sideBySide>
  ```
 */
export const SideBySide: BasicComponentWithPassthroughChildren<
    SideBySideData
> = ({ node, children, htmlId }) => {
    const widths = node.data.props.widths ?? [];
    const [marginStart, marginEnd] = node.data.props.margins ?? [0, 0];
    const gapWidth = node.data.props.gapWidth ?? 0;
    const valigns = node.data.props.valigns ?? [];
    const panels = React.Children.toArray(children).filter(
        (child) => typeof child !== "string" || child.trim(),
    );

    return (
        <div className="side-by-side" id={htmlId} style={{ gap: 0 }}>
            {panels.map((child, i) => (
                <div
                    key={i}
                    style={{
                        flex: Number.isFinite(widths[i])
                            ? `0 0 ${widths[i]}%`
                            : "1 1 0",
                        marginInlineStart: `${marginStart + (i > 0 ? gapWidth / 2 : 0)}%`,
                        marginInlineEnd: `${marginEnd + (i < panels.length - 1 ? gapWidth / 2 : 0)}%`,
                        alignSelf: ALIGN_SELF[valigns[i]] ?? "flex-start",
                    }}
                >
                    {child}
                </div>
            ))}
        </div>
    );
};
