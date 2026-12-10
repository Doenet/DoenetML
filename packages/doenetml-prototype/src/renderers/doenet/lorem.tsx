import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";

type LoremData = {
    props: {
        /** Whether each item is a paragraph; else a sentence or a word. */
        paragraphs: boolean;
    };
};

/**
 * Lorem: placeholder text whose items are texts. A paragraph is drawn as a
 * `<p>`; sentences and words are separated by spaces, as the current core's
 * replacements are.
 */
export const Lorem: BasicComponentWithPassthroughChildren<LoremData> = ({
    node,
    children,
    htmlId,
}) => {
    const items = Array.isArray(children) ? children : [children];
    if (node.data.props.paragraphs) {
        return (
            <div id={htmlId}>
                {items.map((child, index) => (
                    <p key={index}>{child}</p>
                ))}
            </div>
        );
    }
    return (
        <span id={htmlId}>
            {items.map((child, index) => (
                <React.Fragment key={index}>
                    {index > 0 && " "}
                    {child}
                </React.Fragment>
            ))}
        </span>
    );
};
