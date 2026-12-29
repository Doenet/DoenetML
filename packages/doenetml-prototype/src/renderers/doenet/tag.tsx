import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";

type TagData = {
    props: {
        /** Drawn as a self-closing tag, `<name/>` (a `<tage>`). */
        selfClosed?: boolean;
    };
};

/**
 * A `<tag>` (or `<tage>`), drawn as the JS viewer draws it: `<name>` as
 * `code.doenet-tag`, which `viewer.css` colors.
 */
export const Tag: BasicComponentWithPassthroughChildren<TagData> = ({
    node,
    children,
    htmlId,
}) => {
    return (
        <code id={htmlId} className="doenet-tag">
            {"<"}
            {children}
            {node.data.props?.selfClosed ? "/>" : ">"}
        </code>
    );
};
