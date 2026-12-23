import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";

type TagData = { props: unknown };

/** A `<tagc>`, drawn as the JS viewer draws it: `</name>` as `code.doenet-tag`. */
export const TagC: BasicComponentWithPassthroughChildren<TagData> = ({
    children,
    htmlId,
}) => {
    return (
        <code id={htmlId} className="doenet-tag">
            {"</"}
            {children}
            {">"}
        </code>
    );
};
