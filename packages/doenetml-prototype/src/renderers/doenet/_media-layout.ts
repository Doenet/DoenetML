import type React from "react";

/** The current viewer's block layout of an image or a video
 * (`getNonInlineMediaLayoutStyles`). */
export function blockLayout(
    horizontalAlign: string,
    mediaWidth: string | undefined,
) {
    const justifyContent = ["left", "center", "right"].includes(horizontalAlign)
        ? horizontalAlign
        : "center";
    return {
        outerStyle: {
            display: "flex",
            justifyContent,
            margin: "12px 0",
        } as React.CSSProperties,
        innerStyle: { width: "100%" } as React.CSSProperties,
        mediaContainerStyle: {
            display: "flex",
            justifyContent,
            width: "100%",
        } as React.CSSProperties,
        mediaColumnStyle: {
            display: "flex",
            flexDirection: "column",
            width: mediaWidth,
            maxWidth: "100%",
        } as React.CSSProperties,
    };
}

/** The current viewer's layout of an inline image or video. */
export const inlineLayout = {
    outerStyle: {
        display: "inline-block",
        verticalAlign: "middle",
        margin: "12px 0",
    } as React.CSSProperties,
    innerStyle: {
        display: "inline-flex",
        alignItems: "start",
    } as React.CSSProperties,
};
