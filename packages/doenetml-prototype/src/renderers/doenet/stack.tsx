import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";

/**
 * Renders a `<stack>`, and an `<sbsGroup>`, as the JavaScript viewer does
 * (`containerBlock.tsx` in `@doenet/doenetml`): a plain block, its children
 * one above the other.
 */
export const Stack: BasicComponentWithPassthroughChildren = ({
    children,
    htmlId,
}) => {
    return <div id={htmlId}>{children}</div>;
};
