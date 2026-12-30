/**
 * The editors, loaded when one is first drawn, as `@doenet/doenetml`'s
 * `EditorViewerLazy`: their stack (the editor, CodeMirror and its language
 * server, the pretty printer) stays out of what a viewer-only page parses up
 * front. A bundle that takes this package whole (`@doenet/standalone`) keeps
 * them in chunks of their own.
 *
 * Each draws nothing until its code has arrived. A fetch that fails is tried
 * again, and one that still fails draws a message to reload the page, in
 * English, as no language is known out here: with no boundary here, React would unmount the host's
 * whole tree.
 */
import React from "react";
import {
    ChunkLoadErrorBoundary,
    importRendererWithRetry,
} from "@doenet/doenetml-editor/viewer-utils.js";
import type { DoenetEditorHandle, DoenetEditorProps } from "./doenet-editor";
import type { EditorViewer as EditorViewerImpl } from "./editor/editor-viewer";

export type { DoenetEditorHandle, DoenetEditorProps };

const LazyDoenetEditor = React.lazy(async () => {
    const module = await importRendererWithRetry(
        () => import("./doenet-editor"),
        "DoenetEditor",
    );
    return { default: module.DoenetEditor };
});

const LazyEditorViewer = React.lazy(async () => {
    const module = await importRendererWithRetry(
        () => import("./editor/editor-viewer"),
        "EditorViewer",
    );
    return { default: module.EditorViewer };
});

/** The editor both viewers share, around the prototype's viewer
 * (`./doenet-editor`), with its ref. */
export const DoenetEditor = React.forwardRef<
    DoenetEditorHandle,
    DoenetEditorProps
>(function DoenetEditor(props, ref) {
    return (
        <ChunkLoadErrorBoundary>
            <React.Suspense fallback={null}>
                <LazyDoenetEditor {...props} ref={ref} />
            </React.Suspense>
        </ChunkLoadErrorBoundary>
    );
});

/** The prototype's own editor (`./editor/editor-viewer`). */
export function EditorViewer(
    props: React.ComponentProps<typeof EditorViewerImpl>,
) {
    return (
        <ChunkLoadErrorBoundary>
            <React.Suspense fallback={null}>
                <LazyEditorViewer {...props} />
            </React.Suspense>
        </ChunkLoadErrorBoundary>
    );
}
