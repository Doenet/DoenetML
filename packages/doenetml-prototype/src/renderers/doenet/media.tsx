import React from "react";
import { BasicComponent } from "../types";
import { useClickTarget } from "./_click-target";
import { imageUrl, useHostUrls } from "../../viewer/host-urls";
import "./media.css";

/** What an image is laid out by in the flow (ADR 0078). */
type MediaLayout = {
    /** Its width: pixels when `isAbsolute`, else a percent of the line. */
    width: { size: number; isAbsolute: boolean };
    /** `left`, `center` or `right`, when it is a block. */
    horizontalAlign: string;
    /** `block`, or `inline` in the line of text. */
    displayMode: string;
    shortDescription: string;
    hidden: boolean;
};

type ImageData = {
    props: MediaLayout & {
        /** A URL, or a `doenet:` reference to the host's media library. */
        source: string;
        decorative: boolean;
        aspectRatio: number | null;
        /** Whether a click on it is waited on (ADR 0092). */
        clickTarget?: boolean;
    };
};

/** CSS for a width the core settled. */
function widthCss({ size, isAbsolute }: MediaLayout["width"]) {
    if (!Number.isFinite(size)) return undefined;
    return isAbsolute ? `${size}px` : `${size}%`;
}

/** A medium in the flow: in the line of text, or a block aligned left,
 * center or right, as the current core lays one out. */
function MediaBox({
    layout,
    children,
}: React.PropsWithChildren<{ layout: MediaLayout }>) {
    if (layout.displayMode === "inline") {
        return <span className="media media-inline">{children}</span>;
    }
    const align = ["left", "center", "right"].includes(layout.horizontalAlign)
        ? layout.horizontalAlign
        : "center";
    return <div className={`media media-block media-${align}`}>{children}</div>;
}

/**
 * Image: the picture its source names, as wide as the core settled, with
 * its short description as its alternative text (none when decorative). A
 * `doenet:<id>` source is the host's `doenetImagesUrl`'s; another
 * `doenet:` form is drawn as an empty bordered box, as in `DoenetViewer`.
 */
export const Image: BasicComponent<ImageData> = ({ node, htmlId }) => {
    const props = node.data.props;
    const click = useClickTarget("image", node.data.id, props.clickTarget);
    const { doenetImagesUrl } = useHostUrls();
    if (props.hidden) return null;
    const url = imageUrl(doenetImagesUrl, props.source ?? "");
    const style: React.CSSProperties = {
        maxWidth: "100%",
        width: widthCss(props.width),
    };
    if ((props.aspectRatio ?? 0) > 0) {
        style.aspectRatio = String(props.aspectRatio);
    }
    const alt = props.decorative ? "" : props.shortDescription || undefined;
    return (
        <MediaBox layout={props}>
            {url ? (
                <img id={htmlId} src={url} style={style} alt={alt} {...click} />
            ) : (
                <span
                    id={htmlId}
                    className="media-placeholder"
                    style={style}
                    role={alt ? "img" : undefined}
                    aria-label={alt || undefined}
                    {...click}
                />
            )}
        </MediaBox>
    );
};
