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
 * paragraph; sentences and words are separated by spaces, as the current core's
 * replacements are.
 */
export const Lorem: BasicComponentWithPassthroughChildren<LoremData> = ({
    node,
    children,
    htmlId,
}) => {
    const items = Array.isArray(children) ? children : [children];
    if (node.data.props.paragraphs) {
        // Each a paragraph as `<p>` draws one, with no wrapper, as
        // `DoenetViewer` draws the current core's replacement `<p>`s; the
        // first carries the lorem's id, so a reference to it lands there.
        return (
            <>
                {items.map((child, index) => (
                    <div
                        key={index}
                        className="para"
                        role="paragraph"
                        id={index === 0 ? htmlId : undefined}
                    >
                        {child}
                    </div>
                ))}
            </>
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
