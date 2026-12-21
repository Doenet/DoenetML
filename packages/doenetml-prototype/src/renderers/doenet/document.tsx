import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { SubmitAllButton } from "./_check-work";
import { useAppSelector, useAppStore } from "../../state/hooks";
import { darkModeSelector } from "../../state/redux-slices/global";

export const Document: BasicComponentWithPassthroughChildren = ({
    children,
    node,
    htmlId,
}) => {
    // The frame, as `DoenetViewer` draws it: `div.doenet-viewer` (whose
    // styles the old renderers' CSS is scoped to) around the document. It
    // names the theme as `DoenetViewer`'s host does, so the document's
    // colors follow the `darkMode` setting.
    const darkMode = useAppSelector(darkModeSelector);
    // The host's `onInit`, as `DoenetViewer` calls it: with the root
    // element, here this one, once it is mounted.
    const store = useAppStore();
    const onMount = React.useCallback(
        (element: HTMLElement | null) => {
            if (element) store.instance?.host.onInit?.(element);
        },
        [store],
    );
    return (
        <div className="doenet-viewer" data-theme={darkMode ? "dark" : "light"}>
            <article className="doenet-document" id={htmlId} ref={onMount}>
                {children}
                <SubmitAllButton node={node as any} htmlId={htmlId} />
            </article>
        </div>
    );
};
