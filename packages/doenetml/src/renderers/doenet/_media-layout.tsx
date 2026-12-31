import React from "react";

/**
 * An image or a video in the current viewer's frame
 * (`getNonInlineMediaLayoutStyles`): inline, the media and its description
 * side by side; else a block aligned as `horizontalAlign` says, with the
 * description under the media in a column as wide as it. `container` goes
 * on the outer element.
 */
export function MediaFrame(props: {
    id: string;
    inline: boolean;
    horizontalAlign: string;
    mediaWidth: string | undefined;
    media: React.ReactNode;
    description: React.ReactNode;
    container?: React.HTMLAttributes<HTMLDivElement>;
}) {
    const { id, media, description } = props;
    const outer = { ...props.container, id: `${id}-container` };
    if (props.inline) {
        return (
            <div {...outer} style={INLINE_OUTER}>
                <div style={INLINE_INNER}>
                    {media}
                    {description}
                </div>
            </div>
        );
    }
    const justifyContent = ["left", "center", "right"].includes(
        props.horizontalAlign,
    )
        ? props.horizontalAlign
        : "center";
    const row = { display: "flex", justifyContent, width: "100%" };
    return (
        <div
            {...outer}
            style={{ display: "flex", justifyContent, margin: "12px 0" }}
        >
            <div style={{ width: "100%" }}>
                <div style={row}>{media}</div>
                {description && (
                    <div style={row}>
                        <div
                            style={{
                                display: "flex",
                                flexDirection: "column",
                                width: props.mediaWidth,
                                maxWidth: "100%",
                            }}
                        >
                            {description}
                        </div>
                    </div>
                )}
            </div>
        </div>
    );
}

const INLINE_OUTER: React.CSSProperties = {
    display: "inline-block",
    verticalAlign: "middle",
    margin: "12px 0",
};
const INLINE_INNER: React.CSSProperties = {
    display: "inline-flex",
    alignItems: "start",
};
