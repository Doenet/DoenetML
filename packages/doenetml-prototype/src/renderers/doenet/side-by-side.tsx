import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";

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
    };
};

/** A panel's `align-self` for its `valign`; `top` keeps the row's stretch. */
const ALIGN_SELF: Record<string, string> = {
    middle: "center",
    bottom: "flex-end",
};

/**
 * Renders a `<sideBySide>` as the JavaScript viewer does (`sideBySide.tsx`
 * in `@doenet/doenetml`): a flex row at most 850px wide with the usual 12px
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
    const widths = node.data.props.widths ?? [];
    const [marginStart, marginEnd] = node.data.props.margins ?? [0, 0];
    const gapWidth = node.data.props.gapWidth ?? 0;
    const valigns = node.data.props.valigns ?? [];
    const panels = React.Children.toArray(children).filter(
        (child) => typeof child !== "string" || child.trim(),
    );

    return (
        <div
            id={htmlId}
            style={{
                display: "flex",
                maxWidth: "850px",
                margin: "12px 0 12px 0",
            }}
        >
            {panels.map((child, i) => {
                const alignSelf = ALIGN_SELF[valigns[i]];
                return (
                    <span
                        key={i}
                        style={{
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
