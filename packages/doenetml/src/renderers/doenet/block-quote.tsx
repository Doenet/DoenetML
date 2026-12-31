import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";

type BlockQuoteData = {
    props: {
        /** Whether it leads a list item, beside the item's number. */
        renderInlineForListItem?: boolean;
    };
};

/**
 * Renders a `<blockQuote>` as the JavaScript viewer does (`blockQuote.tsx`
 * in `@doenet/doenetml-legacy`): a `<blockquote>` with the browser's own margins,
 * its top margin dropped when it leads a list item so the number lines up
 * with it.
 */
export const BlockQuote: BasicComponentWithPassthroughChildren<
    BlockQuoteData
> = ({ node, children, htmlId }) => {
    return (
        <blockquote
            id={htmlId}
            style={
                node.data.props?.renderInlineForListItem
                    ? { marginTop: 0 }
                    : undefined
            }
        >
            {children}
        </blockquote>
    );
};
