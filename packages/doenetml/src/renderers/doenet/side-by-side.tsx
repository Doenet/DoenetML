import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { asArray } from "./_view-values";

type SideBySideData = {
    props: {
        /** Widths in percent of the row. */
        widths: number[];
        /** The margins on each panel's leading and trailing side, in
         * percent of the row. */
        margins?: number[];
        /** The space between two panels, beside their margins, in percent
         * of the row. */
        gapWidth?: number;
        /** Each panel's vertical alignment: `top`, `middle` or `bottom`. */
        valigns?: string[];
        /** Where it asks a list item's number to sit when it leads the
         * item (`flex-start` or `baseline`), else `none`. */
        listItemInlineAlignment?: string;
    };
};

/** A panel's `align-self` for its `valign`; `top` keeps the row's stretch. */
const ALIGN_SELF: Record<string, string> = {
    middle: "center",
    bottom: "flex-end",
};

/**
 * Renders a `<sideBySide>` as the JavaScript viewer does (`sideBySide.tsx`
 * in `@doenet/doenetml-legacy`): a flex row at most 850px wide with the usual 12px
 * margins, each panel a `<span>` its width wide between its margins, half
 * the gap added on each side between two panels.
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
    const widths = asArray<number | null>(node.data.props.widths);
    const [marginStart = 0, marginEnd = 0] = asArray<number>(
        node.data.props.margins,
    );
    const gapWidth = node.data.props.gapWidth ?? 0;
    const valigns = asArray<string>(node.data.props.valigns);
    const leadsListItem =
        !!node.data.props.listItemInlineAlignment &&
        node.data.props.listItemInlineAlignment !== "none";
    const panels = React.Children.toArray(children).filter(
        (child) => typeof child !== "string" || child.trim(),
    );

    return (
        <div
            id={htmlId}
            style={{
                display: "flex",
                // Leading a list item, the panels sit at the row's top (a
                // panel with no text, a graph, would otherwise take its
                // bottom edge as its baseline) and the row has no top
                // margin, so the number lines up with the first panel.
                ...(leadsListItem && { alignItems: "flex-start" }),
                maxWidth: "850px",
                margin: leadsListItem ? "0 0 12px 0" : "12px 0 12px 0",
            }}
        >
            {panels.map((child, i) => {
                const alignSelf = ALIGN_SELF[valigns[i]];
                return (
                    <span
                        key={i}
                        style={{
                            // A column, so a panel's child is stretched to
                            // the panel's width (a graph's max-width holds
                            // it there) and its first baseline is the
                            // panel's.
                            ...(leadsListItem && {
                                display: "flex",
                                flexDirection: "column",
                            }),
                            marginInlineStart: `${marginStart + (i > 0 ? gapWidth / 2 : 0)}%`,
                            marginInlineEnd: `${marginEnd + (i < panels.length - 1 ? gapWidth / 2 : 0)}%`,
                            width: Number.isFinite(widths[i])
                                ? `${widths[i]}%`
                                : undefined,
                            ...(alignSelf && { alignSelf }),
                        }}
                    >
                        {child}
                    </span>
                );
            })}
        </div>
    );
};
