import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";

/**
 * A `<c>` (or `<attr>`), drawn as the JS viewer draws it: a `<code>` with a
 * 12px block margin. The margin does nothing to an inline element's layout,
 * but its computed style is what the JS viewer's is.
 */
export const C: BasicComponentWithPassthroughChildren = ({
    children,
    htmlId,
}) => {
    return (
        <code id={htmlId} style={{ margin: "12px 0" }}>
            {children}
        </code>
    );
};
