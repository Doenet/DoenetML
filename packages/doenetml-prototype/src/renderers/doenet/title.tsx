import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";

/** A title, drawn where its section or hint draws it, with its html id
 * (`#title1` for `<title name="title1">`, #3352). */
export const Title: BasicComponentWithPassthroughChildren<{}> = ({
    children,
    htmlId,
}) => {
    return (
        <span className="referenced-title" id={htmlId}>
            {children}
        </span>
    );
};
