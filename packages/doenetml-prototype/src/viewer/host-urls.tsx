/**
 * The addresses a host gives for what Doenet serves, as `DoenetViewer`
 * takes them: `doenetViewerUrl`, where a link to another activity goes
 * (`getURLFromRef` in `packages/doenetml/src/Viewer/renderers/ref.tsx`),
 * and `doenetImagesUrl`, where an image from Doenet's media library is
 * (`getUrlForImage` in its `image.tsx`); and `requestScrollTo`, with
 * which a link within the document scrolls a host's pane.
 */
import React from "react";

/** `DoenetViewer`'s default. */
export const DEFAULT_DOENET_VIEWER_URL = "https://doenet.org/activityViewer";
/** `DoenetViewer`'s default. */
export const DEFAULT_DOENET_IMAGES_URL = "https://doenet.org/api/media";

export type HostUrls = {
    doenetViewerUrl: string;
    doenetImagesUrl: string;
    /** Scrolls the document's pane to an offset, for a host that scrolls
     * it itself (`DoenetViewer`'s `requestScrollTo`); none, the browser
     * scrolls. */
    requestScrollTo?: (offset: number) => void;
};

const HostUrlsContext = React.createContext<HostUrls>({
    doenetViewerUrl: DEFAULT_DOENET_VIEWER_URL,
    doenetImagesUrl: DEFAULT_DOENET_IMAGES_URL,
});

export const HostUrlsProvider = HostUrlsContext.Provider;

export function useHostUrls(): HostUrls {
    return React.useContext(HostUrlsContext);
}

/** Where a link to the activity `activityId` goes, as `DoenetViewer`'s. */
export function activityUrl(
    doenetViewerUrl: string,
    activityId: string,
    activityUrlPostfix = "",
): string {
    return `${doenetViewerUrl}/${activityId}${activityUrlPostfix}`;
}

/**
 * Where an image's `source` is: the host's media library for a
 * `doenet:<id>` source (an alphanumeric id, as the current core's
 * `imageId` reads it), none for another `doenet:` form, else the source.
 */
export function imageUrl(doenetImagesUrl: string, source: string): string {
    const id = source.trim().match(/^doenet:([a-zA-Z0-9]+)$/i)?.[1];
    if (id) {
        const separator = doenetImagesUrl.endsWith("/") ? "" : "/";
        return doenetImagesUrl + separator + id;
    }
    return /^\s*doenet:/i.test(source) ? "" : source;
}
