import React from "react";
import { MathJaxWhenReady } from "./_mathjax-when-ready";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";

/**
 * Render a latex string using MathJax. This component is meant to be used inside of other components and not as a renderer on its own.
 *
 * It is also safe to be called when the rendering mode is "server", in which case no MathJax wrapper is added.
 */
export const _ServerSafeMath: React.FC<
    React.PropsWithChildren<{
        latex?: string | null;
        renderMode?: "inline" | "display" | { numbered: string } | "align";
        /** Called once MathJax has typeset it. */
        onTypeset?: () => void;
        /** Typeset synchronously, an input in it being edited
         * (`MathJaxWhenReady`'s `immediate`). */
        immediate?: boolean;
    }>
> = ({ children, latex, renderMode, onTypeset, immediate }) => {
    const onServer = useAppSelector(renderingOnServerSelector);

    const hasLatex = latex != null && latex !== "";

    if (onServer) {
        // Use the JS core's `latex` prop when present; otherwise render the
        // children directly, preserving the rust core's referenced child
        // element (stringifying it would yield "[object Object]").
        return (
            <span className="process-math">{hasLatex ? latex : children}</span>
        );
    }
    let mathStartMarker = "\\(";
    let mathEndMarker = "\\)";
    if (renderMode === "display") {
        mathStartMarker = "\\[";
        mathEndMarker = "\\]";
    } else if (typeof renderMode === "object" && "numbered" in renderMode) {
        mathStartMarker = `\\begin{equation}\\tag{${renderMode.numbered}}`;
        mathEndMarker = "\\end{equation}";
    } else if (renderMode === "align") {
        // As DoenetViewer's: each row carries its `\tag{}` or `\notag`.
        mathStartMarker = "\\begin{align}";
        mathEndMarker = "\\end{align}";
    }

    // better-react-mathjax cannot handle multiple children (it will not update
    // when they change), so create a single string. Without a `latex` prop
    // (rust core) fall back to joining the children. Neither is nothing to
    // typeset, not the word `undefined` (CORE-REQUESTS row 123).
    const latexString = `${mathStartMarker}${
        hasLatex
            ? latex
            : children == null
              ? ""
              : Array.isArray(children)
                ? children.join("")
                : String(children)
    }${mathEndMarker}`;
    return (
        <MathJaxWhenReady onTypeset={onTypeset} immediate={immediate}>
            {latexString}
        </MathJaxWhenReady>
    );
};
