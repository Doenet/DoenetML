import React from "react";
import { SubmitAllButton } from "./_check-work";
import { BasicComponentWithPassthroughChildren } from "../types";
import type { LiPropsInText } from "@doenet/doenetml-worker";

/**
 * A list item. Its list draws its one marker (`ul.css`, `ol.css`), as
 * `DoenetViewer`'s; the core's `label` ("1.", "•") is what a reader of
 * the text sees, and is not drawn again (#3958).
 */
export const Li: BasicComponentWithPassthroughChildren<{
    props: LiPropsInText;
}> = ({ children, node, htmlId }) => {
    return (
        <li id={htmlId}>
            {children}
            <SubmitAllButton node={node as any} htmlId={htmlId} />
        </li>
    );
};
