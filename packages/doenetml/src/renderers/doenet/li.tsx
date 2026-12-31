import React from "react";
import { SubmitAllButton } from "./_check-work";
import { BasicComponentWithPassthroughChildren } from "../types";
import type { LiPropsInText } from "@doenet/doenetml-worker";
// The JavaScript viewer's own rule for an item whose lead holds no first
// line of text (#1673), imported unchanged.
import "@doenet/doenetml-editor/styles/renderers/list.css";

/**
 * Renders an `<li>` as the JavaScript viewer does (`list.tsx` in
 * `@doenet/doenetml-legacy`): the list draws its marker (`listStyleType`, #3350);
 * an item whose lead asks for its top (a graph, an image, a tabular) takes
 * `list-item-marker-anchored`, which gives the marker a line at the item's
 * top to sit on.
 */
export const Li: BasicComponentWithPassthroughChildren<{
    props: LiPropsInText & {
        /** `flex-start`, `baseline` or `none`: how the number lines up
         * with what leads the item. */
        firstChildListItemAlignment?: string;
    };
}> = ({ children, node, htmlId }) => {
    return (
        <li
            id={htmlId}
            className={
                node.data.props.firstChildListItemAlignment === "flex-start"
                    ? "list-item-marker-anchored"
                    : undefined
            }
        >
            {children}
            <SubmitAllButton node={node as any} htmlId={htmlId} unwrapped />
        </li>
    );
};
