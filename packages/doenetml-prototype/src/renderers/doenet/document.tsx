import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { SubmitAllButton } from "./_check-work";
import { Element } from "../element";
import { useAppStore } from "../../state/hooks";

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
    // The host's `onInit`, as `DoenetViewer` calls it: with the root
    // element, here this one, once it is mounted.
    const store = useAppStore();
    const onMount = React.useCallback(
        (element: HTMLElement | null) => {
            if (element) store.instance?.host.onInit?.(element);
        },
        [store],
    );
    const titleId = node.data.props?.title;
    return (
        <article className="doenet-document" id={htmlId} ref={onMount}>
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
