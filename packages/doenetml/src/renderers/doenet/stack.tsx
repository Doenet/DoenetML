import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";

type StackData = { props?: { renderInlineForListItem?: boolean } };

/**
 * Renders a `<stack>`, and an `<sbsGroup>`, as the JavaScript viewer does
 * (`containerBlock.tsx` in `@doenet/doenetml-legacy`): a plain block, its children
 * one above the other. One that leads a list item, itself or through a
 * side-by-side's panel (the view's `renderInlineForListItem`), has no top
 * margin, as `DoenetViewer`'s doesn't (CORE-REQUESTS row 251).
 */
export const Stack: BasicComponentWithPassthroughChildren<StackData> = ({
    node,
    children,
    htmlId,
}) => {
    const style = node.data.props?.renderInlineForListItem
        ? { marginTop: 0 }
        : undefined;
    return (
        <div id={htmlId} style={style}>
            {children}
        </div>
    );
};
