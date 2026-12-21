import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { SubmitAllButton } from "./_check-work";
import { Element } from "../element";

type DocumentData = {
    props: {
        /** The id of its title element, drawn as its heading; none when
         * it has no title. */
        title?: number | null;
    };
};

/** The document: its title as the top-level heading (`<h1>`, as
 * `DoenetViewer` draws a document's title), then its content. */
export const Document: BasicComponentWithPassthroughChildren<DocumentData> = ({
    children,
    node,
    ancestors,
    htmlId,
}) => {
    const titleId = node.data.props?.title;
    return (
        <article className="doenet-document" id={htmlId}>
            {titleId != null ? (
                <h1 className="heading document-title">
                    <Element id={titleId} ancestors={ancestors} />
                </h1>
            ) : null}
            {children}
            <SubmitAllButton node={node as any} htmlId={htmlId} />
        </article>
    );
};
