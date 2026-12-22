import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { ClickTarget } from "./_click-target";
import { DescriptionAsDetails, DescriptionPopover } from "./_description";
import { blockLayout, inlineLayout } from "./_media-layout";
import { renderImageAttribution } from "./_image-attribution";
import { useT } from "../../i18n";
import { doenetImageUrl } from "../../host";
import { useAppStore } from "../../state/hooks";
import { useElementId } from "../utils";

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
        /** A URL, or a `doenet:` media reference. */
        source: string;
        /** The id of the image of Doenet's media library its `doenet:`
         * source names; none for any other source. */
        imageId?: string | null;
        decorative: boolean;
        aspectRatio: number | null;
        /** Whether a click on it is waited on (ADR 0092). */
        clickTarget?: boolean;
        /** Its author and license, as the current core's image sends them;
         * not sent by the cells core yet (#2920). */
        imageName?: string | null;
        authorName?: string | null;
        authorUrl?: string | null;
        originalUrl?: string | null;
        licenseCodes?: string[] | null;
        licenseVersion?: string;
        licenseNames?: string[];
        licenseUrls?: string[];
    };
};

/** CSS for a width the core settled. */
function widthCss({ size, isAbsolute }: MediaLayout["width"]) {
    if (!Number.isFinite(size)) return undefined;
    return isAbsolute ? `${size}px` : `${size}%`;
}

/**
 * Image: the picture its source names, laid out as the current viewer's
 * image renderer lays one out (its `NonInlineMediaWrapper`: a
 * `div#<id>-container` around the picture, centered, left or right, or
 * inline in the line), with its short description as its alternative text
 * (none when decorative) and its `<description>` in a disclosure under it,
 * or behind a button when inline.
 *
 * A `doenet:<id>` source is the image of the host's media library
 * (`doenetImagesUrl`). An image with no picture to show (a `doenet:` source
 * of another form) is, as in the current viewer, a bordered box of its size
 * holding its short description.
 */
export const Image: BasicComponentWithPassthroughChildren<ImageData> = ({
    node,
    htmlId,
    children,
}) => {
    const props = node.data.props;
    const store = useAppStore();
    const id = useElementId(htmlId);
    if (props.hidden) return null;
    // As `DoenetViewer`'s `getUrlForImage`: a `doenet:` source names an
    // image of the host's media library, or, in another form, nothing.
    const url = props.imageId
        ? doenetImageUrl(store.instance?.host, props.imageId)
        : /^\s*doenet:/i.test(props.source ?? "")
          ? ""
          : props.source;
    const mediaWidth = widthCss(props.width);
    const imageStyle: React.CSSProperties = {
        maxWidth: "100%",
        width: mediaWidth,
    };
    if ((props.aspectRatio ?? 0) > 0) {
        imageStyle.aspectRatio = String(props.aspectRatio);
    }
    if (!url) {
        imageStyle.border = "var(--mainBorder)";
    }
    const alt = props.decorative ? "" : props.shortDescription || undefined;
    const inline = props.displayMode === "inline";
    const t = useT();

    // Its `<description>`, the one child drawn.
    const descriptionChild = React.Children.toArray(children).find(
        (child) => typeof child !== "string",
    );
    // Its author and license, at the bottom of the description; on their
    // own they still make one, as in the current viewer.
    const attribution = renderImageAttribution({
        t,
        idPrefix: id,
        imageName: props.imageName,
        authorName: props.authorName,
        authorUrl: props.authorUrl,
        originalUrl: props.originalUrl,
        licenseCodes: props.licenseCodes,
        licenseVersion: props.licenseVersion,
        licenseNames: props.licenseNames,
        licenseUrls: props.licenseUrls,
    });
    let descriptionId: string | undefined = undefined;
    let description: React.ReactNode = null;
    if (descriptionChild || attribution) {
        descriptionId = `${id}-description-content`;
        const content = (
            <div id={descriptionId}>
                {descriptionChild}
                {attribution}
            </div>
        );
        description = inline ? (
            <DescriptionPopover>{content}</DescriptionPopover>
        ) : (
            <DescriptionAsDetails>{content}</DescriptionAsDetails>
        );
    }

    const img = (
        <img
            id={id}
            src={url}
            style={imageStyle}
            alt={alt}
            aria-details={descriptionId}
        />
    );
    // As the current viewer: the picture is a click target, a block unless
    // the image is inline, when something waits on its click and its short
    // description can name the button.
    const media = url ? (
        <ClickTarget
            type="image"
            id={node.data.id}
            clickTarget={props.clickTarget && !!alt}
            block={!inline}
            ariaDetails={descriptionId}
        >
            {img}
        </ClickTarget>
    ) : (
        <div id={id} style={imageStyle}>
            {props.shortDescription}
        </div>
    );

    if (inline) {
        return (
            <div id={`${id}-container`} style={inlineLayout.outerStyle}>
                <div style={inlineLayout.innerStyle}>
                    {media}
                    {description}
                </div>
            </div>
        );
    }
    const { outerStyle, innerStyle, mediaContainerStyle, mediaColumnStyle } =
        blockLayout(props.horizontalAlign, mediaWidth);
    return (
        <div id={`${id}-container`} style={outerStyle}>
            <div style={innerStyle}>
                <div style={mediaContainerStyle}>{media}</div>
                {description && (
                    <div style={mediaContainerStyle}>
                        <div style={mediaColumnStyle}>{description}</div>
                    </div>
                )}
            </div>
        </div>
    );
};
