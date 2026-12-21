import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { SubmitAllButton } from "./_check-work";
import { useAppSelector } from "../../state/hooks";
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
    return (
        <div className="doenet-viewer" data-theme={darkMode ? "dark" : "light"}>
            <div className="doenet-document" id={htmlId}>
                {children}
                <SubmitAllButton node={node as any} htmlId={htmlId} />
            </div>
        </div>
    );
};
