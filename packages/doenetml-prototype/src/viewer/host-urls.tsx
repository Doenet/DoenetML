/**
 * The addresses a host gives for what Doenet serves, as `DoenetViewer`
 * takes them: `doenetViewerUrl`, where a link to another activity goes
 * (`getURLFromRef` in `packages/doenetml/src/Viewer/renderers/ref.tsx`).
 */
import React from "react";

/** `DoenetViewer`'s default. */
export const DEFAULT_DOENET_VIEWER_URL = "https://doenet.org/activityViewer";

export type HostUrls = { doenetViewerUrl: string };

const HostUrlsContext = React.createContext<HostUrls>({
    doenetViewerUrl: DEFAULT_DOENET_VIEWER_URL,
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
