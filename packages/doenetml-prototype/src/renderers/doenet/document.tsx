import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { SubmitAllButton } from "./_check-work";
import { Element } from "../element";
import { useAppSelector, useAppStore } from "../../state/hooks";
import { darkModeSelector } from "../../state/redux-slices/global";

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
    // element, here the document, once it is mounted.
    const store = useAppStore();
    const onMount = React.useCallback(
        (element: HTMLElement | null) => {
            if (element) store.instance?.host.onInit?.(element);
        },
        [store],
    );
    // The frame, as `DoenetViewer` draws it: `div.doenet-viewer` (whose
    // styles the old renderers' CSS is scoped to) around the document. It
    // names the theme as `DoenetViewer`'s host does, so the document's
    // colors follow the `darkMode` setting. The document names it too: as
    // a root of the prototype's CSS (postcss.config.js), it takes the
    // theme's variables itself rather than inheriting them.
    const theme = useAppSelector(darkModeSelector) ? "dark" : "light";
    const titleId = node.data.props?.title;
    return (
        <div className="doenet-viewer" data-theme={theme}>
            <div
                className="doenet-document"
                id={htmlId}
                data-theme={theme}
                ref={onMount}
            >
                {titleId != null ? (
                    <h1 className="heading document-title">
                        <Element id={titleId} ancestors={ancestors} />
                    </h1>
                ) : null}
                {children}
                <SubmitAllButton node={node as any} htmlId={htmlId} />
            </div>
        </div>
    );
};
