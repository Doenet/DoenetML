import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";

type LoremData = {
    props: {
        /** Whether each item is a paragraph; else a sentence or a word. */
        paragraphs: boolean;
    };
};

/**
 * Whether a text is one of a lorem's paragraphs, which `Text` then draws
 * as a paragraph (`div.para`) with its own id, as `DoenetViewer` draws the
 * current core's replacement `<p>`s.
 */
export const LoremParagraphContext = React.createContext(false);

/**
 * Lorem: placeholder text whose items are texts, in a span with the lorem's
 * id, as `DoenetViewer` draws it. A paragraph is drawn as a paragraph
 * (`LoremParagraphContext`); sentences and words are separated by spaces,
 * as the current core's replacements are.
 */
export const Lorem: BasicComponentWithPassthroughChildren<LoremData> = ({
    node,
    children,
    htmlId,
}) => {
    const items = Array.isArray(children) ? children : [children];
    if (node.data.props.paragraphs) {
        return (
            <span id={htmlId}>
                <LoremParagraphContext.Provider value={true}>
                    {items}
                </LoremParagraphContext.Provider>
            </span>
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
