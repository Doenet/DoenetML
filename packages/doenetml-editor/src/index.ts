import "./styles/DoenetML.css";
import "@doenet/ui-components/style.css";
import "./styles/editor.css";

export {
    DoenetEditor,
    type DoenetEditorProps,
    type EditorFrameProps,
} from "./DoenetEditor";
// The lazy wrapper, not `EditorViewer` itself: a static path to that would
// put the editor stack in every bundle's eager chunk. See
// `EditorViewer/EditorViewerLazy.tsx`.
export { EditorViewerLazy } from "./EditorViewer/EditorViewerLazy";
export { default as VariantSelect } from "./EditorViewer/VariantSelect";
export type {
    DoenetEditorHandle,
    ViewerLocation,
} from "./EditorViewer/EditorViewer";
export type { EditorHostProps } from "./EditorViewer/hostProps";
export type { DiagnosticsTabId } from "./EditorViewer/DiagnosticsResponseTabs";
export type { DiagnosticsSummary } from "./EditorViewer/diagnostics";
export type { EditorEmbeddedViewerProps } from "./EditorViewer/embeddedViewer";
