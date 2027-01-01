import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { Element } from "../element";

type FigureData = {
    props: {
        /** The caption as text, when there is no `<caption>` child. */
        caption: string;
        /** The `<caption>` child, drawn in the caption; null without one. */
        captionChild: number | null;
        /** "Figure 2" and "Figure 2: ", as the core composes them. */
        figureName: string;
        figureNamePrefix: string;
        suppressFigureNameInCaption: boolean;
        /** Whether it leads a list item, beside the item's number. */
        renderInlineForListItem?: boolean;
    };
};

/**
 * The height of one line of text in `el`'s font, measured with an "A" as the
 * JavaScript viewer measures it.
 */
function lineHeight(el: HTMLElement) {
    const probe = document.createElement(el.nodeName);
    probe.setAttribute(
        "style",
        "margin:0; padding:0; font-family:inherit; font-size:inherit",
    );
    probe.textContent = "A";
    el.parentNode?.appendChild(probe);
    const height = probe.clientHeight;
    probe.remove();
    return height;
}

/**
 * Renders a `<figure>` as the JavaScript viewer does (`figure.tsx` in
 * `@doenet/doenetml-legacy`): its content, then a `<figcaption>` (which labels the
 * figure) holding the figure's name in bold and its caption, centered on one
 * line and aligned to the start once it takes two or more, as LaTeX does.
 */
export const Figure: BasicComponentWithPassthroughChildren<FigureData> = ({
    node,
    children,
    htmlId,
    ancestors,
}) => {
    const {
        caption,
        captionChild,
        figureName,
        figureNamePrefix,
        suppressFigureNameInCaption,
        renderInlineForListItem,
    } = node.data.props;
    const captionId = htmlId ? `${htmlId}_caption` : undefined;

    const captionRef = React.useRef<HTMLElement>(null);
    const [textAlign, setTextAlign] = React.useState<"left" | "center">(
        "center",
    );
    React.useLayoutEffect(() => {
        const figcaption = captionRef.current;
        if (!figcaption) {
            return;
        }
        const measure = () => {
            const line = lineHeight(figcaption);
            const lines = line ? Math.round(figcaption.offsetHeight / line) : 0;
            setTextAlign(lines >= 2 ? "left" : "center");
        };
        measure();
        if (typeof ResizeObserver === "undefined") {
            return;
        }
        const observer = new ResizeObserver(measure);
        observer.observe(figcaption);
        return () => observer.disconnect();
    }, []);

    const description =
        captionChild != null ? (
            <Element id={captionChild} ancestors={ancestors} />
        ) : (
            caption || null
        );
    const name = suppressFigureNameInCaption ? null : (
        <strong>{captionChild != null ? figureNamePrefix : figureName}</strong>
    );

    return (
        <figure
            id={htmlId}
            style={{
                margin: renderInlineForListItem
                    ? "0 0 12px 0"
                    : "12px 0 12px 0",
            }}
            aria-labelledby={captionId}
        >
            {children}
            <figcaption id={captionId} ref={captionRef}>
                {/* The aligned box the line count is measured on, around
                    the name and caption, as in the JavaScript viewer. */}
                <div style={{ textAlign }}>
                    {name || description ? (
                        <div>
                            {name}
                            {description}
                        </div>
                    ) : null}
                </div>
            </figcaption>
        </figure>
    );
};
