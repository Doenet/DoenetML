/**
 * The editors, loaded when one is first drawn, as `@doenet/doenetml`'s
 * `EditorViewerLazy`: their stack (the legacy editor and its viewer,
 * CodeMirror and its language server, the pretty printer) stays out of
 * what a viewer-only page parses up front. A bundle that takes this
 * package whole (`@doenet/standalone`) keeps them in chunks of their own.
 *
 * Each draws nothing until its code has arrived, as the legacy package's
 * does.
 */
import React from "react";
import type { DoenetEditorHandle, DoenetEditorProps } from "./doenet-editor";
import type { EditorViewer as EditorViewerImpl } from "./editor/editor-viewer";

export type { DoenetEditorHandle, DoenetEditorProps };

const LazyDoenetEditor = React.lazy(() =>
    import("./doenet-editor").then((m) => ({ default: m.DoenetEditor })),
);

const LazyEditorViewer = React.lazy(() =>
    import("./editor/editor-viewer").then((m) => ({
        default: m.EditorViewer,
    })),
);

/** The legacy editor around the prototype's viewer (`./doenet-editor`),
 * with its ref. */
export const DoenetEditor = React.forwardRef<
    DoenetEditorHandle,
    DoenetEditorProps
>(function DoenetEditor(props, ref) {
    return (
        <React.Suspense fallback={null}>
            <LazyDoenetEditor {...props} ref={ref} />
        </React.Suspense>
    );
});

/** The prototype's own editor (`./editor/editor-viewer`). */
export function EditorViewer(
    props: React.ComponentProps<typeof EditorViewerImpl>,
) {
    return (
        <React.Suspense fallback={null}>
            <LazyEditorViewer {...props} />
        </React.Suspense>
    );
}
