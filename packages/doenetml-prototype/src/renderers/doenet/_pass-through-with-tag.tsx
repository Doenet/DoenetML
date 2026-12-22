import React from "react";
import { SubmitAllButton } from "./_check-work";
import { BasicComponentWithPassthroughChildren } from "../types";

/**
 * A _PassThroughWithTag component is a special component that cannot be directly authored.
 * It renders `node` as an HTML element with the same tag name (e.g. if `node.name` is "em",
 * it renders `<em>`).
 */
export const _PassThroughWithTag: BasicComponentWithPassthroughChildren<{}> = ({
    children,
    node,
    htmlId,
}) => {
    // A `<div>` or `<span>` with section-wide check work (ADR 0097) ends
    // with its button; an element that can hold nothing (`<br>`) gets no
    // children at all.
    const checkWork = (
        node.data as { props?: { createSubmitAllButton?: boolean } }
    ).props?.createSubmitAllButton;
    if (!checkWork) {
        return React.createElement(node.name, { id: htmlId }, children);
    }
    return React.createElement(
        node.name,
        { id: htmlId },
        children,
        <SubmitAllButton key="submit-all" node={node as any} htmlId={htmlId} />,
    );
};
