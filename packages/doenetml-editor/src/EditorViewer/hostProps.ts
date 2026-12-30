import type React from "react";
import type { EditorEmbeddedViewerProps } from "./embeddedViewer";

/**
 * What the package that draws the editor supplies: the parts that belong to
 * its viewer and its core, which this package knows nothing of. All required,
 * so that a package can't leave one out and get another viewer's.
 */
export type EditorHostProps = {
    /**
     * The viewer to render the document with, beside the code. Read at every
     * render, so pass a stable component (one defined at module level): a new
     * one each render remounts the viewer.
     */
    viewerComponent: React.ComponentType<EditorEmbeddedViewerProps>;
    /**
     * The URL of the core worker the code editor's language server runs. A
     * function, called as the editor renders, because a page may set the URL
     * after it has drawn the editor and before the editor's chunk has loaded.
     */
    getDoenetWorkerUrl: () => string | undefined;
    /** The version of DoenetML, shown in the editor's footer. */
    doenetmlVersion: string;
};
