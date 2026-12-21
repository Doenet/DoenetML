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
    // The theme, as `DoenetViewer`'s `data-theme` wrapper names it, so the
    // document's colors (`layout.css`) follow the `darkMode` setting.
    const darkMode = useAppSelector(darkModeSelector);
    return (
        <article
            className="doenet-document"
            id={htmlId}
            data-theme={darkMode ? "dark" : "light"}
        >
            {children}
            <SubmitAllButton node={node as any} htmlId={htmlId} />
        </article>
    );
};
