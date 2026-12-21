import React from "react";
import { SubmitAllButton } from "./_check-work";
import { BasicComponentWithPassthroughChildren } from "../types";
import type { LiPropsInText } from "@doenet/doenetml-worker";

export const Li: BasicComponentWithPassthroughChildren<{
    props: LiPropsInText;
}> = ({ children, node, annotation, ancestors, htmlId }) => {
    // The list draws its items' markers (`listStyleType`, #3350); the
    // core's `label` ("1.", "•") is what a reader of the text sees.
    return (
        <li id={htmlId}>
            {children}
            <SubmitAllButton node={node as any} htmlId={htmlId} />
        </li>
    );
};
