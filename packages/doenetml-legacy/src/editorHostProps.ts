import type { EditorHostProps } from "@doenet/doenetml-editor";
import { DocViewer } from "./Viewer/DocViewer";
import { doenetGlobalConfig } from "./global-config";

/**
 * What this package supplies `@doenet/doenetml-editor`'s editor, wherever it
 * draws one (`DoenetEditor` and the `<codeEditor>` renderer). Typing it here is
 * also the compile-time check that `DocViewer` accepts every prop the editor
 * passes its viewer, with compatible types: if `EditorEmbeddedViewerProps` and
 * `DocViewer`'s props drift apart, this stops compiling.
 */
export const editorHostProps: EditorHostProps = {
    viewerComponent: DocViewer,
    getLanguageServerCore: () => ({
        doenetWorkerUrl: doenetGlobalConfig.doenetWorkerUrl,
    }),
    doenetmlVersion: DOENETML_VERSION,
};
