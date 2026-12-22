import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { SubmitAllButton } from "./_check-work";
import { useAppStore } from "../../state/hooks";

export const Document: BasicComponentWithPassthroughChildren = ({
    children,
    node,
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
    return (
        <article className="doenet-document" id={htmlId} ref={onMount}>
            {children}
            <SubmitAllButton node={node as any} htmlId={htmlId} />
        </article>
    );
};
