import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";

/**
 * Placeholder text as the core API sends it (ADR 0119): a `<lorem>` whose
 * children are its items, each a text, and `paragraphs` when each is a
 * paragraph. The current core sends the text it generates in its place,
 * so this prints what that does: each paragraph as a `<p>`, and words or
 * sentences one after another, a space between each.
 */
export const Lorem: BasicComponentWithPassthroughChildren<{
    props: { paragraphs?: boolean };
}> = ({ node, children }) => {
    const items = React.Children.toArray(children);
    if (node.data.props.paragraphs) {
        return (
            <React.Fragment>
                {items.map((item, i) => (
                    <p key={i}>{item}</p>
                ))}
            </React.Fragment>
        );
    }
    return (
        <React.Fragment>
            {items.map((item, i) => (
                <React.Fragment key={i}>
                    {i > 0 ? " " : null}
                    {item}
                </React.Fragment>
            ))}
        </React.Fragment>
    );
};
